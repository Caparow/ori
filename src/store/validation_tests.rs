use super::{Store, validation_error};
use crate::error::{ErrorCode, OriError};
use crate::operations::into_arguments;
use serde_json::json;
use tokio::sync::broadcast::error::TryRecvError;

#[tokio::test]
async fn project_add_validates_before_registration() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let project = root.join("project");
    std::fs::create_dir(&project)?;
    let store = Store::for_test(root.join("home"))?;
    let mut changes = store.subscribe();
    for args in [
        json!({}),
        json!({"project":42}),
        json!({"project":"relative"}),
        json!({"project":project,"key":42}),
        json!({"project":project,"key":" "}),
    ] {
        let error = store
            .call("project_add", into_arguments(args))
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidArgument);
    }
    assert_eq!(
        store.call("project_list", Default::default()).await?["projects"],
        json!([])
    );
    assert!(!project.join(".ori").exists());
    assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));
    Ok(())
}

#[tokio::test]
async fn project_add_notifies_once_per_canonical_root() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let parent = root.join("parent");
    let nested = parent.join("nested");
    let child = nested.join("child");
    std::fs::create_dir_all(&child)?;
    let alias = root.join("alias");
    std::os::unix::fs::symlink(&parent, &alias)?;
    let store = Store::for_test(root.join("home"))?;
    let mut changes = store.subscribe();
    let add = |args| store.call("project_add", into_arguments(args));
    let status = |path: &std::path::Path| {
        store.call("project_status", into_arguments(json!({"project":path})))
    };
    let receipt = json!({"project":parent,"key":"PAR"});
    assert_eq!(add(receipt.clone()).await?, receipt);
    let change = changes.try_recv()?;
    assert_eq!(change.project, parent.to_str().unwrap());
    assert_eq!(change.generation, status(&parent).await?["generation"]);
    assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));
    for args in [
        receipt.clone(),
        json!({"project":parent}),
        json!({"project":format!("{}/.", parent.display())}),
        json!({"project":alias}),
    ] {
        assert_eq!(add(args).await?, receipt);
        assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));
    }
    let error = add(json!({"project":parent,"key":"OTHER"}))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(change.generation, status(&parent).await?["generation"]);
    assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));

    let sub = json!({"project":nested,"key":"SUB"});
    assert_eq!(add(sub.clone()).await?, sub);
    let change = changes.try_recv()?;
    assert_eq!(change.project, nested.to_str().unwrap());
    let resolved = status(&child).await?;
    assert_eq!(resolved["project"], sub["project"]);
    assert_eq!(change.generation, resolved["generation"]);
    assert_eq!(add(json!({"project":parent})).await?, receipt);
    assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));
    Ok(())
}

#[test]
fn typed_refusal_keeps_its_fix() {
    let refused =
        validation_error(OriError::invalid_input("bad path", "Give an absolute path.").into());
    assert_eq!(refused.code, ErrorCode::InvalidArgument);
    assert_eq!(refused.message, "bad path");
    assert_eq!(refused.fix, "Give an absolute path.");
}

#[test]
fn untyped_error_becomes_invalid_argument() {
    let refused = validation_error(anyhow::anyhow!("choose root or parent"));
    assert_eq!(refused.code, ErrorCode::InvalidArgument);
    assert_eq!(refused.message, "choose root or parent");
    assert_eq!(
        refused.fix,
        OriError::new(ErrorCode::InvalidArgument, "").fix
    );
}

#[test]
fn relative_registration_path_carries_the_path_fix() {
    let args = json!({"project": "relative/project"});
    let op = crate::operations::lookup("project_add").unwrap();
    let refused = validation_error(op.validate(args.as_object().unwrap()).unwrap_err());
    assert_eq!(refused.code, ErrorCode::InvalidArgument);
    assert_eq!(refused.message, "invalid project: Absolute path.");
    assert_eq!(refused.fix, "Give an absolute path.");
}
