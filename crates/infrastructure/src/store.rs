use crate::StoreError;
use application::ContextRenderer;
use domain::{
    Diagnostic, DocumentKind, DocumentSummary, ProfileSummary, ProjectIdentity, RenderBudget,
    RenderedContext, RenderedDocument,
};
use rusqlite::{Connection, OptionalExtension, params};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Store {
    path: PathBuf,
}

const SCHEMA_SQL: &str = r#"PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);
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
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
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
    ON profile_documents(profile_id, position, document_id);"#;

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
        let store = Self::open_existing(path);
        store.prepare_database_directory(path)?;
        let connection = Connection::open(path)?;
        store.set_private_file_permissions(path)?;
        connection.execute_batch(SCHEMA_SQL)?;
        Ok(())
    }

    fn prepare_database_directory(&self, path: &Path) -> Result<(), StoreError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| StoreError::Io(error.to_string()))?;
            self.set_private_directory_permissions(parent)?;
        }
        Ok(())
    }

    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let store = Self::open_existing(path);
        let connection = store.connection()?;
        store.ensure_schema(&connection)?;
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
        let profile = self.validate_name(profile, "profile name")?;
        let repository_root = self.path_to_database_value(identity.repository_root())?;
        let connection = self.connection_with_schema()?;
        let transaction = connection.unchecked_transaction()?;
        let profile_id = self.find_profile_id(&transaction, profile)?;
        let existing = self.existing_project_link(&transaction, &repository_root)?;
        if self.is_existing_project_link(existing, profile_id, identity, profile)? {
            return Ok(());
        }
        self.insert_project_link(&transaction, identity, &repository_root, profile_id)?;
        transaction.commit()?;
        Ok(())
    }

    fn existing_project_link(
        &self,
        connection: &Connection,
        repository_root: &str,
    ) -> Result<Option<(i64, String)>, StoreError> {
        connection
            .query_row(
                "SELECT profile_id, p.name
                 FROM project_profiles pp
                 JOIN profiles p ON p.id = pp.profile_id
                 WHERE pp.repository_root = ?1",
                [repository_root],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(StoreError::from)
    }

    fn is_existing_project_link(
        &self,
        existing: Option<(i64, String)>,
        profile_id: i64,
        identity: &ProjectIdentity,
        profile: &str,
    ) -> Result<bool, StoreError> {
        match existing {
            None => Ok(false),
            Some((existing_profile_id, _)) if existing_profile_id == profile_id => Ok(true),
            Some((_, existing_profile)) => Err(StoreError::Conflict(format!(
                "project '{}' is already linked to profile '{}'; unlink it before linking '{}'",
                identity.project_key(),
                existing_profile,
                profile,
            ))),
        }
    }

    fn insert_project_link(
        &self,
        connection: &rusqlite::Transaction<'_>,
        identity: &ProjectIdentity,
        repository_root: &str,
        profile_id: i64,
    ) -> Result<(), StoreError> {
        connection.execute(
            "INSERT INTO project_profiles(
                 project_key, repository_root, profile_id, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?4)",
            params![
                identity.project_key(),
                repository_root,
                profile_id,
                self.now_timestamp()
            ],
        )?;
        Ok(())
    }

    pub fn list_project_links(&self) -> Result<Vec<(String, PathBuf, String)>, StoreError> {
        let connection = self.connection_with_schema()?;
        self.query_project_links(&connection)
    }

    fn query_project_links(
        &self,
        connection: &Connection,
    ) -> Result<Vec<(String, PathBuf, String)>, StoreError> {
        connection
            .prepare(
                "SELECT pp.project_key, pp.repository_root, p.name
                 FROM project_profiles pp
                 JOIN profiles p ON p.id = pp.profile_id
                 ORDER BY pp.project_key, pp.repository_root",
            )?
            .query_map([], |row| self.project_link_from_row(row))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    fn project_link_from_row(
        &self,
        row: &rusqlite::Row<'_>,
    ) -> rusqlite::Result<(String, PathBuf, String)> {
        let repository_root: String = row.get(1)?;
        Ok((row.get(0)?, PathBuf::from(repository_root), row.get(2)?))
    }

    pub fn unlink_project(&self, repository_root: &Path) -> Result<(), StoreError> {
        let repository_root = self.path_to_database_value(repository_root)?;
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
        let repository_root = self.path_to_database_value(repository_root)?;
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
                vec![Diagnostic::new(
                    "project_unlinked",
                    "repository has no linked fwalk profile",
                )],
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
        let slug = self.validate_slug(slug)?;
        let title = self.validate_title(title)?;
        let body = self.canonical_body(body);
        let connection = self.connection_with_schema()?;
        let timestamp = self.now_timestamp();
        connection
            .execute(
                "INSERT INTO documents(slug, title, kind, body, enabled, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 1, ?5, ?5)",
                params![slug, title, kind.as_str(), body, timestamp],
            )
            .map_err(|error| self.map_conflict(error))?;
        Ok(())
    }

    pub fn list_documents(&self) -> Result<Vec<DocumentSummary>, StoreError> {
        let connection = self.connection_with_schema()?;
        connection
            .prepare(
                "SELECT id, slug, title, kind, enabled, created_at, updated_at
                 FROM documents ORDER BY slug, id",
            )?
            .query_map([], |row| self.document_summary_from_row(row))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    pub fn show_document(&self, slug: &str) -> Result<(DocumentSummary, String), StoreError> {
        let connection = self.connection_with_schema()?;
        connection
            .query_row(
                "SELECT id, slug, title, kind, enabled, created_at, updated_at, body
                 FROM documents WHERE slug = ?1",
                [slug],
                |row| self.document_with_body_from_row(row),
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
        self.ensure_update_has_content(title, body)?;
        let connection = self.connection_with_schema()?;
        let changed = self.execute_document_update(&connection, slug, title, body)?;
        self.ensure_document_changed(slug, changed)
    }

    fn ensure_update_has_content(
        &self,
        title: Option<&str>,
        body: Option<&str>,
    ) -> Result<(), StoreError> {
        if title.is_none() && body.is_none() {
            return Err(StoreError::InvalidInput(
                "provide --title or --file".to_string(),
            ));
        }
        Ok(())
    }

    fn execute_document_update(
        &self,
        connection: &Connection,
        slug: &str,
        title: Option<&str>,
        body: Option<&str>,
    ) -> Result<usize, StoreError> {
        let timestamp = self.now_timestamp();
        match (title, body) {
            (Some(title), Some(body)) => Ok(connection.execute(
                "UPDATE documents SET title = ?1, body = ?2, updated_at = ?3 WHERE slug = ?4",
                params![
                    self.validate_title(title)?,
                    self.canonical_body(body),
                    timestamp,
                    slug
                ],
            )?),
            (Some(title), None) => Ok(connection.execute(
                "UPDATE documents SET title = ?1, updated_at = ?2 WHERE slug = ?3",
                params![self.validate_title(title)?, timestamp, slug],
            )?),
            (None, Some(body)) => Ok(connection.execute(
                "UPDATE documents SET body = ?1, updated_at = ?2 WHERE slug = ?3",
                params![self.canonical_body(body), timestamp, slug],
            )?),
            (None, None) => Ok(0),
        }
    }

    fn ensure_document_changed(&self, slug: &str, changed: usize) -> Result<(), StoreError> {
        if changed == 0 {
            return Err(StoreError::NotFound(format!("document '{slug}'")));
        }
        Ok(())
    }

    pub fn update_document_enabled(&self, slug: &str, enabled: bool) -> Result<(), StoreError> {
        let connection = self.connection_with_schema()?;
        let changed = connection.execute(
            "UPDATE documents SET enabled = ?1, updated_at = ?2 WHERE slug = ?3",
            params![enabled as i64, self.now_timestamp(), slug],
        )?;
        if changed == 0 {
            return Err(StoreError::NotFound(format!("document '{slug}'")));
        }
        Ok(())
    }

    pub fn delete_document(&self, slug: &str) -> Result<(), StoreError> {
        let connection = self.connection_with_schema()?;
        let transaction = connection.unchecked_transaction()?;
        let document_id = self.find_document_id(&transaction, slug)?;
        transaction.execute("DELETE FROM documents WHERE id = ?1", [document_id])?;
        transaction.commit()?;
        Ok(())
    }

    pub fn create_profile(&self, name: &str) -> Result<(), StoreError> {
        let name = self.validate_name(name, "profile name")?;
        let connection = self.connection_with_schema()?;
        connection
            .execute(
                "INSERT INTO profiles(name, created_at, updated_at) VALUES (?1, ?2, ?2)",
                params![name, self.now_timestamp()],
            )
            .map_err(|error| self.map_conflict(error))?;
        Ok(())
    }

    pub fn list_profiles(&self) -> Result<Vec<ProfileSummary>, StoreError> {
        let connection = self.connection_with_schema()?;
        connection
            .prepare("SELECT id, name, created_at, updated_at FROM profiles ORDER BY name, id")?
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get(2)?,
                    row.get(3)?,
                ))
            })?
            .map(|profile| {
                let (id, name, created_at, updated_at) = profile?;
                Ok(ProfileSummary::new((
                    id,
                    name,
                    self.profile_document_slugs(&connection, id)?,
                    created_at,
                    updated_at,
                )))
            })
            .collect()
    }

    pub fn show_profile(&self, name: &str) -> Result<ProfileSummary, StoreError> {
        self.list_profiles()?
            .into_iter()
            .find(|profile| profile.name() == name)
            .ok_or_else(|| StoreError::NotFound(format!("profile '{name}'")))
    }

    pub fn add_document_to_profile(&self, profile: &str, slug: &str) -> Result<(), StoreError> {
        let connection = self.connection_with_schema()?;
        let transaction = connection.unchecked_transaction()?;
        let profile_id = self.find_profile_id(&transaction, profile)?;
        let document_id = self.find_document_id(&transaction, slug)?;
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
            params![self.now_timestamp(), profile_id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn remove_document_from_profile(
        &self,
        profile: &str,
        slug: &str,
    ) -> Result<(), StoreError> {
        let connection = self.connection_with_schema()?;
        let transaction = connection.unchecked_transaction()?;
        let profile_id = self.find_profile_id(&transaction, profile)?;
        let document_id = self.find_document_id(&transaction, slug)?;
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
            params![self.now_timestamp(), profile_id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn activate_profile(&self, name: &str) -> Result<(), StoreError> {
        let connection = self.connection_with_schema()?;
        let profile_id = self.find_profile_id(&connection, name)?;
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
        self.ensure_schema(&connection)?;
        Ok(connection)
    }

    fn render_context(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, StoreError> {
        let connection = self.connection_with_schema()?;
        let Some(profile_name) = self.selected_profile_name(profile, &connection)? else {
            return Ok(self.no_active_profile_context());
        };
        let profile_id = self.find_profile_id(&connection, &profile_name)?;
        let documents = self.load_rendered_documents(&connection, profile_id)?;
        let text = self.render_documents(&documents);
        if text.len() > budget.max_bytes() {
            return Ok(self.over_budget_context(profile_name, text.len(), budget));
        }
        Ok(RenderedContext::new((
            Some(profile_name),
            documents,
            text,
            Vec::new(),
        )))
    }

    fn selected_profile_name(
        &self,
        profile: Option<&str>,
        connection: &Connection,
    ) -> Result<Option<String>, StoreError> {
        match profile {
            Some(name) => Ok(Some(name.to_string())),
            None => self.active_profile_name_with_connection(connection),
        }
    }

    fn no_active_profile_context(&self) -> RenderedContext {
        RenderedContext::new((
            None,
            Vec::new(),
            String::new(),
            vec![Diagnostic::new(
                "no_active_profile",
                "no profile is active; activate one with 'fwalk profile activate NAME'",
            )],
        ))
    }

    fn load_rendered_documents(
        &self,
        connection: &Connection,
        profile_id: i64,
    ) -> Result<Vec<RenderedDocument>, StoreError> {
        connection
            .prepare(
                "SELECT d.id, d.slug, d.title, d.kind, d.body, pd.position
                 FROM profile_documents pd
                 JOIN documents d ON d.id = pd.document_id
                 WHERE pd.profile_id = ?1 AND d.enabled = 1
                 ORDER BY pd.position, d.id",
            )?
            .query_map([profile_id], |row| {
                Ok(RenderedDocument::new((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    self.parse_kind(&row.get::<_, String>(3)?)
                        .map_err(|error| self.to_sql_error(error))?,
                    row.get(4)?,
                    row.get(5)?,
                )))
            })?
            .collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    fn over_budget_context(
        &self,
        profile_name: String,
        rendered_bytes: usize,
        budget: RenderBudget,
    ) -> RenderedContext {
        RenderedContext::new((
            Some(profile_name),
            Vec::new(),
            String::new(),
            vec![Diagnostic::new(
                "context_over_budget",
                format!(
                    "active profile renders {rendered_bytes} bytes, over the {} byte limit",
                    budget.max_bytes()
                ),
            )],
        ))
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

impl ContextRenderer for Store {
    fn render_active_context(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, application::ApplicationError> {
        match self.render_context(profile, budget) {
            Ok(context) => Ok(context),
            Err(StoreError::MissingDatabase) => Ok(self.missing_database_context()),
            Err(error) => Ok(self.error_context(error)),
        }
    }
}

impl Store {
    fn missing_database_context(&self) -> RenderedContext {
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

    fn error_context(&self, error: StoreError) -> RenderedContext {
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

    fn ensure_schema(&self, connection: &Connection) -> Result<(), StoreError> {
        let version = self.read_schema_version(connection)?;
        self.validate_schema_version(connection, version)
    }

    fn read_schema_version(&self, connection: &Connection) -> Result<Option<i64>, StoreError> {
        connection
            .query_row("SELECT version FROM schema_version LIMIT 1", [], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|error| self.schema_query_error(error))
    }

    fn validate_schema_version(
        &self,
        connection: &Connection,
        version: Option<i64>,
    ) -> Result<(), StoreError> {
        match version {
            Some(1) => self.ensure_project_schema(connection),
            Some(value) => Err(StoreError::Schema(format!(
                "unsupported schema version {value}"
            ))),
            None => Err(StoreError::Schema("schema version is missing".to_string())),
        }
    }

    fn ensure_project_schema(&self, connection: &Connection) -> Result<(), StoreError> {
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

    fn schema_query_error(&self, error: rusqlite::Error) -> StoreError {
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

    fn document_summary_from_row(
        &self,
        row: &rusqlite::Row<'_>,
    ) -> rusqlite::Result<DocumentSummary> {
        Ok(DocumentSummary::new((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            self.parse_kind(&row.get::<_, String>(3)?)
                .map_err(|error| self.to_sql_error(error))?,
            row.get::<_, i64>(4)? != 0,
            row.get(5)?,
            row.get(6)?,
        )))
    }

    fn document_with_body_from_row(
        &self,
        row: &rusqlite::Row<'_>,
    ) -> rusqlite::Result<(DocumentSummary, String)> {
        Ok((self.document_summary_from_row(row)?, row.get(7)?))
    }

    fn profile_document_slugs(
        &self,
        connection: &Connection,
        profile_id: i64,
    ) -> Result<Vec<String>, StoreError> {
        connection
            .prepare(
                "SELECT d.slug FROM profile_documents pd JOIN documents d ON d.id = pd.document_id
             WHERE pd.profile_id = ?1 ORDER BY pd.position, d.id",
            )?
            .query_map([profile_id], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(StoreError::from)
    }

    fn find_document_id(&self, connection: &Connection, slug: &str) -> Result<i64, StoreError> {
        connection
            .query_row("SELECT id FROM documents WHERE slug = ?1", [slug], |row| {
                row.get(0)
            })
            .optional()?
            .ok_or_else(|| StoreError::NotFound(format!("document '{slug}'")))
    }

    fn find_profile_id(&self, connection: &Connection, name: &str) -> Result<i64, StoreError> {
        connection
            .query_row("SELECT id FROM profiles WHERE name = ?1", [name], |row| {
                row.get(0)
            })
            .optional()?
            .ok_or_else(|| StoreError::NotFound(format!("profile '{name}'")))
    }

    fn validate_slug<'a>(&self, slug: &'a str) -> Result<&'a str, StoreError> {
        if slug.is_empty()
            || !slug.chars().all(|character| {
                character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || ".-_".contains(character)
            })
            || !slug.chars().next().is_some_and(|character| {
                character.is_ascii_lowercase() || character.is_ascii_digit()
            })
        {
            return Err(StoreError::InvalidInput(
            "slug must start with a lowercase letter or digit and contain only lowercase letters, digits, '.', '-' or '_'".to_string(),
        ));
        }
        Ok(slug)
    }

    fn validate_title<'a>(&self, title: &'a str) -> Result<&'a str, StoreError> {
        if title.trim().is_empty() {
            return Err(StoreError::InvalidInput(
                "title must not be empty".to_string(),
            ));
        }
        Ok(title)
    }

    fn validate_name<'a>(&self, name: &'a str, label: &str) -> Result<&'a str, StoreError> {
        if name.trim().is_empty() {
            return Err(StoreError::InvalidInput(format!(
                "{label} must not be empty"
            )));
        }
        Ok(name)
    }

    fn path_to_database_value(&self, path: &Path) -> Result<String, StoreError> {
        path.to_str()
            .map(ToOwned::to_owned)
            .ok_or_else(|| StoreError::InvalidInput("repository root must be UTF-8".to_string()))
    }

    fn canonical_body(&self, body: &str) -> String {
        body.trim_end_matches(['\r', '\n']).to_string()
    }

    fn parse_kind(&self, value: &str) -> Result<DocumentKind, StoreError> {
        value.parse().map_err(StoreError::InvalidInput)
    }

    fn to_sql_error(&self, error: StoreError) -> rusqlite::Error {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error))
    }

    fn map_conflict(&self, error: rusqlite::Error) -> StoreError {
        match error {
            rusqlite::Error::SqliteFailure(_, Some(message)) if message.contains("UNIQUE") => {
                StoreError::Conflict("a document slug or profile name already exists".to_string())
            }
            other => StoreError::from(other),
        }
    }

    fn render_documents(&self, documents: &[RenderedDocument]) -> String {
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

    fn now_timestamp(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or_default()
    }

    fn set_private_directory_permissions(&self, path: &Path) -> Result<(), StoreError> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o700))
                .map_err(|error| StoreError::Io(error.to_string()))?;
        }
        Ok(())
    }

    fn set_private_file_permissions(&self, path: &Path) -> Result<(), StoreError> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o600))
                .map_err(|error| StoreError::Io(error.to_string()))?;
        }
        Ok(())
    }
}
