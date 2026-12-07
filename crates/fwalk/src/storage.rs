use crate::{
    Diagnostic, DocumentKind, DocumentSummary, ProfileSummary, ProjectIdentity, RenderBudget,
    RenderedContext, RenderedDocument,
};
use rusqlite::{Connection, OptionalExtension, params};
use std::fmt::{Display, Formatter};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
pub enum StoreError {
    Io(String),
    Sqlite(String),
    MissingDatabase,
    Schema(String),
    Conflict(String),
    NotFound(String),
    InvalidInput(String),
}

impl Display for StoreError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(message) => write!(formatter, "I/O error: {message}"),
            Self::Sqlite(message) => write!(formatter, "SQLite error: {message}"),
            Self::MissingDatabase => {
                formatter.write_str("database does not exist; run 'fwalk init' first")
            }
            Self::Schema(message) => write!(formatter, "database schema error: {message}"),
            Self::Conflict(message) => write!(formatter, "conflict: {message}"),
            Self::NotFound(message) => write!(formatter, "not found: {message}"),
            Self::InvalidInput(message) => write!(formatter, "invalid input: {message}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error.to_string())
    }
}

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn resolve_default_path() -> Result<PathBuf, StoreError> {
        let xdg_data_home = std::env::var_os("XDG_DATA_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        let home = std::env::var_os("HOME").map(PathBuf::from);
        Self::resolve_path(xdg_data_home.as_deref(), home.as_deref())
    }

    pub fn resolve_path(
        xdg_data_home: Option<&Path>,
        home: Option<&Path>,
    ) -> Result<PathBuf, StoreError> {
        let data_home = xdg_data_home
            .map(Path::to_path_buf)
            .or_else(|| home.map(|path| path.join(".local/share")))
            .ok_or_else(|| StoreError::Io("HOME or XDG_DATA_HOME must be set".to_string()))?;
        Ok(data_home.join("gbrennon").join("fwalk.sqlite3"))
    }

    pub fn initialize(path: &Path) -> Result<(), StoreError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| StoreError::Io(error.to_string()))?;
            set_private_directory_permissions(parent)?;
        }
        let connection = Connection::open(path)?;
        set_private_file_permissions(path)?;
        connection.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS schema_version (
                 version INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS documents (
                 id INTEGER PRIMARY KEY,
                 slug TEXT NOT NULL UNIQUE,
                 title TEXT NOT NULL,
                 kind TEXT NOT NULL CHECK(kind IN ('instruction', 'spec', 'plan')),
                 body TEXT NOT NULL,
                 enabled INTEGER NOT NULL DEFAULT 1 CHECK(enabled IN (0, 1)),
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS profiles (
                 id INTEGER PRIMARY KEY,
                 name TEXT NOT NULL UNIQUE,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS profile_documents (
                 profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                 document_id INTEGER NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
                 position INTEGER NOT NULL,
                 PRIMARY KEY(profile_id, document_id),
                 UNIQUE(profile_id, position)
             );
             CREATE TABLE IF NOT EXISTS settings (
                 key TEXT PRIMARY KEY,
                 value TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS project_profiles (
                 id INTEGER PRIMARY KEY,
                 project_key TEXT NOT NULL,
                 repository_root TEXT NOT NULL UNIQUE,
                 profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS project_profiles_key
                 ON project_profiles(project_key, repository_root);
             INSERT INTO schema_version(version)
                 SELECT 1 WHERE NOT EXISTS (SELECT 1 FROM schema_version);
             CREATE INDEX IF NOT EXISTS profile_documents_order
                 ON profile_documents(profile_id, position, document_id);",
        )?;
        Ok(())
    }

    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let store = Self::open_existing(path);
        let connection = store.connection()?;
        ensure_schema(&connection)?;
        Ok(store)
    }

    pub fn open_existing(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn link_project(
        &self,
        identity: &ProjectIdentity,
        profile: &str,
    ) -> Result<(), StoreError> {
        let profile = validate_name(profile, "profile name")?;
        let repository_root = path_to_database_value(identity.repository_root())?;
        let mut connection = self.connection_with_schema()?;
        let transaction = connection.transaction()?;
        let profile_id = find_profile_id(&transaction, profile)?;
        let existing: Option<(i64, String)> = transaction
            .query_row(
                "SELECT profile_id, p.name
                 FROM project_profiles pp
                 JOIN profiles p ON p.id = pp.profile_id
                 WHERE pp.repository_root = ?1",
                [&repository_root],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if let Some((existing_profile_id, existing_profile)) = existing {
            if existing_profile_id == profile_id {
                return Ok(());
            }
            return Err(StoreError::Conflict(format!(
                "project '{}' is already linked to profile '{}'; unlink it before linking '{}'",
                identity.project_key(),
                existing_profile,
                profile,
            )));
        }
        transaction.execute(
            "INSERT INTO project_profiles(
                 project_key, repository_root, profile_id, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?4)",
            params![
                identity.project_key(),
                repository_root,
                profile_id,
                now_timestamp()
            ],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn list_project_links(&self) -> Result<Vec<(String, PathBuf, String)>, StoreError> {
        let connection = self.connection_with_schema()?;
        let mut statement = connection.prepare(
            "SELECT pp.project_key, pp.repository_root, p.name
             FROM project_profiles pp
             JOIN profiles p ON p.id = pp.profile_id
             ORDER BY pp.project_key, pp.repository_root",
        )?;
        let rows = statement.query_map([], |row| {
            let repository_root: String = row.get(1)?;
            Ok((row.get(0)?, PathBuf::from(repository_root), row.get(2)?))
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    pub fn unlink_project(&self, repository_root: &Path) -> Result<(), StoreError> {
        let repository_root = path_to_database_value(repository_root)?;
        let connection = self.connection_with_schema()?;
        let changed = connection.execute(
            "DELETE FROM project_profiles WHERE repository_root = ?1",
            [&repository_root],
        )?;
        if changed == 0 {
            return Err(StoreError::NotFound(format!(
                "project mapping for '{repository_root}'"
            )));
        }
        Ok(())
    }

    pub fn profile_for_project(
        &self,
        repository_root: &Path,
    ) -> Result<Option<String>, StoreError> {
        let repository_root = path_to_database_value(repository_root)?;
        let connection = self.connection_with_schema()?;
        connection
            .query_row(
                "SELECT p.name
                 FROM project_profiles pp
                 JOIN profiles p ON p.id = pp.profile_id
                 WHERE pp.repository_root = ?1",
                [&repository_root],
                |row| row.get(0),
            )
            .optional()
            .map_err(StoreError::from)
    }

    pub fn render_project_context(
        &self,
        repository_root: &Path,
        budget: RenderBudget,
    ) -> Result<RenderedContext, StoreError> {
        let Some(profile) = self.profile_for_project(repository_root)? else {
            return Ok(RenderedContext::new((
                None,
                Vec::new(),
                String::new(),
                Vec::new(),
            )));
        };
        self.render_context(Some(&profile), budget)
    }

    pub fn add_document(
        &self,
        kind: DocumentKind,
        slug: &str,
        title: &str,
        body: &str,
    ) -> Result<(), StoreError> {
        let slug = validate_slug(slug)?;
        let title = validate_title(title)?;
        let body = canonical_body(body);
        let connection = self.connection_with_schema()?;
        let timestamp = now_timestamp();
        connection
            .execute(
                "INSERT INTO documents(slug, title, kind, body, enabled, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 1, ?5, ?5)",
                params![slug, title, kind.as_str(), body, timestamp],
            )
            .map_err(map_conflict)?;
        Ok(())
    }

    pub fn list_documents(&self) -> Result<Vec<DocumentSummary>, StoreError> {
        let connection = self.connection_with_schema()?;
        let mut statement = connection.prepare(
            "SELECT id, slug, title, kind, enabled, created_at, updated_at
             FROM documents ORDER BY slug, id",
        )?;
        let rows = statement.query_map([], document_summary_from_row)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    pub fn show_document(&self, slug: &str) -> Result<(DocumentSummary, String), StoreError> {
        let connection = self.connection_with_schema()?;
        connection
            .query_row(
                "SELECT id, slug, title, kind, enabled, created_at, updated_at, body
                 FROM documents WHERE slug = ?1",
                [slug],
                |row| {
                    Ok((
                        DocumentSummary::new((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            parse_kind(&row.get::<_, String>(3)?).map_err(to_sql_error)?,
                            row.get::<_, i64>(4)? != 0,
                            row.get(5)?,
                            row.get(6)?,
                        )),
                        row.get(7)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| StoreError::NotFound(format!("document '{slug}'")))
    }

    pub fn update_document(
        &self,
        slug: &str,
        title: Option<&str>,
        body: Option<&str>,
    ) -> Result<(), StoreError> {
        if title.is_none() && body.is_none() {
            return Err(StoreError::InvalidInput(
                "provide --title or --file".to_string(),
            ));
        }
        let connection = self.connection_with_schema()?;
        let timestamp = now_timestamp();
        let changed = match (title, body) {
            (Some(title), Some(body)) => connection.execute(
                "UPDATE documents SET title = ?1, body = ?2, updated_at = ?3 WHERE slug = ?4",
                params![
                    validate_title(title)?,
                    canonical_body(body),
                    timestamp,
                    slug
                ],
            )?,
            (Some(title), None) => connection.execute(
                "UPDATE documents SET title = ?1, updated_at = ?2 WHERE slug = ?3",
                params![validate_title(title)?, timestamp, slug],
            )?,
            (None, Some(body)) => connection.execute(
                "UPDATE documents SET body = ?1, updated_at = ?2 WHERE slug = ?3",
                params![canonical_body(body), timestamp, slug],
            )?,
            (None, None) => 0,
        };
        if changed == 0 {
            return Err(StoreError::NotFound(format!("document '{slug}'")));
        }
        Ok(())
    }

    pub fn update_document_enabled(&self, slug: &str, enabled: bool) -> Result<(), StoreError> {
        let connection = self.connection_with_schema()?;
        let changed = connection.execute(
            "UPDATE documents SET enabled = ?1, updated_at = ?2 WHERE slug = ?3",
            params![enabled as i64, now_timestamp(), slug],
        )?;
        if changed == 0 {
            return Err(StoreError::NotFound(format!("document '{slug}'")));
        }
        Ok(())
    }

    pub fn delete_document(&self, slug: &str) -> Result<(), StoreError> {
        let mut connection = self.connection_with_schema()?;
        let transaction = connection.transaction()?;
        let document_id = find_document_id(&transaction, slug)?;
        transaction.execute("DELETE FROM documents WHERE id = ?1", [document_id])?;
        transaction.commit()?;
        Ok(())
    }

    pub fn create_profile(&self, name: &str) -> Result<(), StoreError> {
        let name = validate_name(name, "profile name")?;
        let connection = self.connection_with_schema()?;
        connection
            .execute(
                "INSERT INTO profiles(name, created_at, updated_at) VALUES (?1, ?2, ?2)",
                params![name, now_timestamp()],
            )
            .map_err(map_conflict)?;
        Ok(())
    }

    pub fn list_profiles(&self) -> Result<Vec<ProfileSummary>, StoreError> {
        let connection = self.connection_with_schema()?;
        let mut statement = connection
            .prepare("SELECT id, name, created_at, updated_at FROM profiles ORDER BY name, id")?;
        let profile_rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get(2)?,
                row.get(3)?,
            ))
        })?;
        let mut profiles = Vec::new();
        for profile in profile_rows {
            let (id, name, created_at, updated_at) = profile?;
            profiles.push(ProfileSummary::new((
                id,
                name,
                profile_document_slugs(&connection, id)?,
                created_at,
                updated_at,
            )));
        }
        Ok(profiles)
    }

    pub fn show_profile(&self, name: &str) -> Result<ProfileSummary, StoreError> {
        self.list_profiles()?
            .into_iter()
            .find(|profile| profile.name() == name)
            .ok_or_else(|| StoreError::NotFound(format!("profile '{name}'")))
    }

    pub fn add_document_to_profile(&self, profile: &str, slug: &str) -> Result<(), StoreError> {
        let mut connection = self.connection_with_schema()?;
        let transaction = connection.transaction()?;
        let profile_id = find_profile_id(&transaction, profile)?;
        let document_id = find_document_id(&transaction, slug)?;
        let already_member: Option<i64> = transaction
            .query_row(
                "SELECT position FROM profile_documents WHERE profile_id = ?1 AND document_id = ?2",
                params![profile_id, document_id],
                |row| row.get(0),
            )
            .optional()?;
        if already_member.is_some() {
            return Err(StoreError::Conflict(format!(
                "document '{slug}' is already in profile '{profile}'"
            )));
        }
        let position: i64 = transaction.query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM profile_documents WHERE profile_id = ?1",
            [profile_id],
            |row| row.get(0),
        )?;
        transaction.execute(
            "INSERT INTO profile_documents(profile_id, document_id, position) VALUES (?1, ?2, ?3)",
            params![profile_id, document_id, position],
        )?;
        transaction.execute(
            "UPDATE profiles SET updated_at = ?1 WHERE id = ?2",
            params![now_timestamp(), profile_id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn remove_document_from_profile(
        &self,
        profile: &str,
        slug: &str,
    ) -> Result<(), StoreError> {
        let mut connection = self.connection_with_schema()?;
        let transaction = connection.transaction()?;
        let profile_id = find_profile_id(&transaction, profile)?;
        let document_id = find_document_id(&transaction, slug)?;
        let changed = transaction.execute(
            "DELETE FROM profile_documents WHERE profile_id = ?1 AND document_id = ?2",
            params![profile_id, document_id],
        )?;
        if changed == 0 {
            return Err(StoreError::NotFound(format!(
                "document '{slug}' in profile '{profile}'"
            )));
        }
        transaction.execute(
            "UPDATE profiles SET updated_at = ?1 WHERE id = ?2",
            params![now_timestamp(), profile_id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn activate_profile(&self, name: &str) -> Result<(), StoreError> {
        let connection = self.connection_with_schema()?;
        let profile_id = find_profile_id(&connection, name)?;
        connection.execute(
            "INSERT INTO settings(key, value) VALUES ('active_profile_id', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [profile_id.to_string()],
        )?;
        Ok(())
    }

    pub fn active_profile_name(&self) -> Result<Option<String>, StoreError> {
        let connection = self.connection_with_schema()?;
        let profile_id: Option<i64> = connection
            .query_row(
                "SELECT value FROM settings WHERE key = 'active_profile_id'",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .map(|value| value.parse::<i64>())
            .transpose()
            .map_err(|_| {
                StoreError::Schema("active profile setting is not an integer".to_string())
            })?;
        profile_id
            .map(|id| {
                connection
                    .query_row("SELECT name FROM profiles WHERE id = ?1", [id], |row| {
                        row.get(0)
                    })
                    .optional()
                    .map_err(StoreError::from)
                    .and_then(|name| {
                        name.ok_or_else(|| {
                            StoreError::Schema("active profile does not exist".to_string())
                        })
                    })
            })
            .transpose()
            .map(|value| value.flatten())
    }

    fn connection(&self) -> Result<Connection, StoreError> {
        if !self.path.exists() {
            return Err(StoreError::MissingDatabase);
        }
        let connection = Connection::open(&self.path)?;
        connection.execute_batch("PRAGMA foreign_keys = ON;")?;
        Ok(connection)
    }

    fn connection_with_schema(&self) -> Result<Connection, StoreError> {
        let connection = self.connection()?;
        ensure_schema(&connection)?;
        Ok(connection)
    }

    fn render_context(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, StoreError> {
        let connection = self.connection_with_schema()?;
        let selected_profile = match profile {
            Some(name) => Some(name.to_string()),
            None => self.active_profile_name_with_connection(&connection)?,
        };
        let Some(profile_name) = selected_profile else {
            return Ok(RenderedContext::new((
                None,
                Vec::new(),
                String::new(),
                vec![Diagnostic::new(
                    "no_active_profile",
                    "no profile is active; activate one with 'fwalk profile activate NAME'",
                )],
            )));
        };
        let profile_id = find_profile_id(&connection, &profile_name)?;
        let mut statement = connection.prepare(
            "SELECT d.id, d.slug, d.title, d.kind, d.body, pd.position
             FROM profile_documents pd
             JOIN documents d ON d.id = pd.document_id
             WHERE pd.profile_id = ?1 AND d.enabled = 1
             ORDER BY pd.position, d.id",
        )?;
        let rows = statement.query_map([profile_id], |row| {
            Ok(RenderedDocument::new((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                parse_kind(&row.get::<_, String>(3)?).map_err(to_sql_error)?,
                row.get(4)?,
                row.get(5)?,
            )))
        })?;
        let documents = rows.collect::<Result<Vec<_>, _>>()?;
        let text = render_documents(&documents);
        if text.len() > budget.max_bytes() {
            return Ok(RenderedContext::new((
                Some(profile_name.clone()),
                Vec::new(),
                String::new(),
                vec![Diagnostic::new(
                    "context_over_budget",
                    format!(
                        "active profile renders {} bytes, over the {} byte limit",
                        text.len(),
                        budget.max_bytes()
                    ),
                )],
            )));
        }
        Ok(RenderedContext::new((
            Some(profile_name),
            documents,
            text,
            Vec::new(),
        )))
    }

    fn active_profile_name_with_connection(
        &self,
        connection: &Connection,
    ) -> Result<Option<String>, StoreError> {
        let profile_id: Option<i64> = connection
            .query_row(
                "SELECT value FROM settings WHERE key = 'active_profile_id'",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .map(|value| value.parse::<i64>())
            .transpose()
            .map_err(|_| {
                StoreError::Schema("active profile setting is not an integer".to_string())
            })?;
        profile_id
            .map(|id| {
                connection
                    .query_row("SELECT name FROM profiles WHERE id = ?1", [id], |row| {
                        row.get(0)
                    })
                    .optional()
                    .map_err(StoreError::from)
                    .and_then(|name| {
                        name.ok_or_else(|| {
                            StoreError::Schema("active profile does not exist".to_string())
                        })
                    })
            })
            .transpose()
            .map(|value| value.flatten())
    }
}

impl crate::ContextRenderer for Store {
    fn render_active_context(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, StoreError> {
        match self.render_context(profile, budget) {
            Ok(context) => Ok(context),
            Err(StoreError::MissingDatabase) => Ok(missing_database_context()),
            Err(error) => Ok(error_context(error)),
        }
    }
}

fn missing_database_context() -> RenderedContext {
    RenderedContext::new((
        None,
        Vec::new(),
        String::new(),
        vec![Diagnostic::new(
            "database_missing",
            "database does not exist; run 'fwalk init' to create it",
        )],
    ))
}

fn error_context(error: StoreError) -> RenderedContext {
    let code = match error {
        StoreError::Schema(_) => "schema_incompatible",
        StoreError::Sqlite(_) => "database_unavailable",
        StoreError::Io(_) => "database_unavailable",
        _ => "context_render_failed",
    };
    RenderedContext::new((
        None,
        Vec::new(),
        String::new(),
        vec![Diagnostic::new(code, error.to_string())],
    ))
}

fn ensure_schema(connection: &Connection) -> Result<(), StoreError> {
    let version: Option<i64> = match connection
        .query_row("SELECT version FROM schema_version LIMIT 1", [], |row| {
            row.get(0)
        })
        .optional()
    {
        Ok(version) => version,
        Err(error) => return Err(schema_query_error(error)),
    };
    match version {
        Some(1) => ensure_project_schema(connection),
        Some(value) => Err(StoreError::Schema(format!(
            "unsupported schema version {value}"
        ))),
        None => Err(StoreError::Schema("schema version is missing".to_string())),
    }
}

fn ensure_project_schema(connection: &Connection) -> Result<(), StoreError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS project_profiles (
             id INTEGER PRIMARY KEY,
             project_key TEXT NOT NULL,
             repository_root TEXT NOT NULL UNIQUE,
             profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
             created_at INTEGER NOT NULL,
             updated_at INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS project_profiles_key
             ON project_profiles(project_key, repository_root);",
    )?;
    Ok(())
}

fn schema_query_error(error: rusqlite::Error) -> StoreError {
    match error {
        rusqlite::Error::SqliteFailure(code, _) => match code.code {
            rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked => {
                StoreError::Sqlite(code.to_string())
            }
            _ => StoreError::Schema(code.to_string()),
        },
        other => StoreError::Schema(other.to_string()),
    }
}

fn document_summary_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DocumentSummary> {
    Ok(DocumentSummary::new((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        parse_kind(&row.get::<_, String>(3)?).map_err(to_sql_error)?,
        row.get::<_, i64>(4)? != 0,
        row.get(5)?,
        row.get(6)?,
    )))
}

fn profile_document_slugs(
    connection: &Connection,
    profile_id: i64,
) -> Result<Vec<String>, StoreError> {
    let mut statement = connection.prepare(
        "SELECT d.slug FROM profile_documents pd JOIN documents d ON d.id = pd.document_id
         WHERE pd.profile_id = ?1 ORDER BY pd.position, d.id",
    )?;
    let rows = statement.query_map([profile_id], |row| row.get(0))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(StoreError::from)
}

fn find_document_id(connection: &Connection, slug: &str) -> Result<i64, StoreError> {
    connection
        .query_row("SELECT id FROM documents WHERE slug = ?1", [slug], |row| {
            row.get(0)
        })
        .optional()?
        .ok_or_else(|| StoreError::NotFound(format!("document '{slug}'")))
}

fn find_profile_id(connection: &Connection, name: &str) -> Result<i64, StoreError> {
    connection
        .query_row("SELECT id FROM profiles WHERE name = ?1", [name], |row| {
            row.get(0)
        })
        .optional()?
        .ok_or_else(|| StoreError::NotFound(format!("profile '{name}'")))
}

fn validate_slug(slug: &str) -> Result<&str, StoreError> {
    if slug.is_empty()
        || !slug.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || ".-_".contains(character)
        })
        || !slug
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
    {
        return Err(StoreError::InvalidInput(
            "slug must start with a lowercase letter or digit and contain only lowercase letters, digits, '.', '-' or '_'".to_string(),
        ));
    }
    Ok(slug)
}

fn validate_title(title: &str) -> Result<&str, StoreError> {
    if title.trim().is_empty() {
        return Err(StoreError::InvalidInput(
            "title must not be empty".to_string(),
        ));
    }
    Ok(title)
}

fn validate_name<'a>(name: &'a str, label: &str) -> Result<&'a str, StoreError> {
    if name.trim().is_empty() {
        return Err(StoreError::InvalidInput(format!(
            "{label} must not be empty"
        )));
    }
    Ok(name)
}

fn path_to_database_value(path: &Path) -> Result<String, StoreError> {
    path.to_str()
        .map(ToOwned::to_owned)
        .ok_or_else(|| StoreError::InvalidInput("repository root must be UTF-8".to_string()))
}

fn canonical_body(body: &str) -> String {
    body.trim_end_matches(['\r', '\n']).to_string()
}

fn parse_kind(value: &str) -> Result<DocumentKind, StoreError> {
    value.parse().map_err(StoreError::InvalidInput)
}

fn to_sql_error(error: StoreError) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error))
}

fn map_conflict(error: rusqlite::Error) -> StoreError {
    match error {
        rusqlite::Error::SqliteFailure(_, Some(message)) if message.contains("UNIQUE") => {
            StoreError::Conflict("a document slug or profile name already exists".to_string())
        }
        other => StoreError::from(other),
    }
}

fn render_documents(documents: &[RenderedDocument]) -> String {
    documents
        .iter()
        .map(|document| {
            format!(
                "<!-- fwalk document kind={} slug={} title={} -->\n{}\n<!-- /fwalk document -->\n",
                document.kind(),
                document.slug(),
                document.title(),
                document.body()
            )
        })
        .collect()
}

fn now_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

fn set_private_directory_permissions(path: &Path) -> Result<(), StoreError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))
            .map_err(|error| StoreError::Io(error.to_string()))?;
    }
    Ok(())
}

fn set_private_file_permissions(path: &Path) -> Result<(), StoreError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
            .map_err(|error| StoreError::Io(error.to_string()))?;
    }
    Ok(())
}
