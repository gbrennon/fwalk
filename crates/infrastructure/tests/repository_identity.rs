use infrastructure::{GitRepositoryIdentityResolver, StoreError};
use std::fs;
use std::process::Command;

#[test]
fn resolver_returns_git_root_when_called_from_nested_directory() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let repository = directory.path().join("my-app");
    let nested = repository.join("src");
    fs::create_dir_all(&nested).expect("create nested directory");
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&repository)
        .status()
        .expect("run git init");
    assert!(status.success());

    let identity = GitRepositoryIdentityResolver::new(&nested)
        .current()
        .expect("resolve repository identity");

    assert_eq!(identity.project_key(), "my-app");
    assert_eq!(
        identity.repository_root(),
        repository.canonicalize().unwrap()
    );
}

#[test]
fn resolver_rejects_non_git_directory() {
    let directory = tempfile::tempdir().expect("temporary directory");

    let error = GitRepositoryIdentityResolver::new(directory.path())
        .current()
        .expect_err("non-git directory must fail");

    assert!(matches!(error, StoreError::NotFound(_)));
}
