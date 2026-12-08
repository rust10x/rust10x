type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

use super::*;
use rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY;
use uuid::Uuid;

#[tokio::test]
async fn test_model_chat_bmc_update_preserves_creation_fields() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(None).await?;
	let id = create_chat(&mm, "Original").await?;
	let before = ChatBmc::get(&mm, id).await?;

	// -- Exec
	let count = ChatBmc::update(
		&mm,
		id,
		ChatForUpdate {
			title: Some("Renamed".into()),
			..Default::default()
		},
	)
	.await?;
	let after = ChatBmc::get(&mm, id).await?;

	// -- Check
	assert_eq!(before.id, id);
	assert_eq!(before.title, "Original");
	assert_eq!(before.ctime, before.mtime);
	assert_eq!(count, 1);
	assert_eq!(after.title, "Renamed");
	assert_eq!(after.description, None);
	assert_eq!(after.ctime, before.ctime);

	Ok(())
}

#[tokio::test]
async fn test_model_chat_bmc_update_description_only() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(None).await?;
	let id = ChatBmc::create(
		&mm,
		ChatForCreate {
			title: "Original title".into(),
			description: Some("Original description".into()),
		},
	)
	.await?;
	let old_mtime = EpochUs::from(0);
	mm.db()
		.exec("UPDATE chat SET mtime = ?1 WHERE id = ?2", (old_mtime, id))
		.await?;
	let before = ChatBmc::get(&mm, id).await?;

	// -- Exec
	let count = ChatBmc::update(
		&mm,
		id,
		ChatForUpdate {
			description: Some("New description".into()),
			..Default::default()
		},
	)
	.await?;
	let after = ChatBmc::get(&mm, id).await?;

	// -- Check
	assert_eq!(before.description.as_deref(), Some("Original description"));
	assert_eq!(count, 1);
	assert_eq!(after.description.as_deref(), Some("New description"));
	assert_eq!(after.title, before.title);
	assert_eq!(after.ctime, before.ctime);
	assert_ne!(after.mtime, old_mtime);

	Ok(())
}

#[tokio::test]
async fn test_model_chat_bmc_update_multiple_fields() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(None).await?;
	let id = create_chat(&mm, "Original").await?;
	let other_id = create_chat(&mm, "Unchanged").await?;

	// -- Exec
	let count = ChatBmc::update(
		&mm,
		id,
		ChatForUpdate {
			title: Some("Renamed".into()),
			description: Some("New description".into()),
		},
	)
	.await?;
	let chat = ChatBmc::get(&mm, id).await?;
	let other = ChatBmc::get(&mm, other_id).await?;

	// -- Check
	assert_eq!(count, 1);
	assert_eq!(chat.title, "Renamed");
	assert_eq!(chat.description.as_deref(), Some("New description"));
	assert_eq!(other.title, "Unchanged");
	assert_eq!(other.description, None);

	Ok(())
}

#[tokio::test]
async fn test_model_message_bmc_update_preserves_chat_and_author() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(None).await?;
	let chat_id = create_chat(&mm, "Conversation").await?;
	let id = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::Ai,
			content: "Original".into(),
		},
	)
	.await?;
	let before = MessageBmc::get(&mm, id).await?;

	// -- Exec
	let count = MessageBmc::update(
		&mm,
		id,
		MessageForUpdate {
			content: Some("Edited".into()),
		},
	)
	.await?;
	let after = MessageBmc::get(&mm, id).await?;

	// -- Check
	assert_eq!(before.ctime, before.mtime);
	assert_eq!(count, 1);
	assert_eq!(after.id, id);
	assert_eq!(after.chat_id, chat_id);
	assert_eq!(after.author, Author::Ai);
	assert_eq!(after.content, "Edited");
	assert_eq!(after.ctime, before.ctime);

	Ok(())
}

#[tokio::test]
async fn test_model_message_bmc_create_rejects_missing_chat() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(None).await?;
	let chat_id = Id::from(Uuid::now_v7());

	// -- Exec
	let result = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::User,
			content: "No parent".into(),
		},
	)
	.await;

	// -- Check
	assert!(matches!(
		result,
		Err(Error::Rusqlite(rusqlite::Error::SqliteFailure(err, _))) if err.extended_code == SQLITE_CONSTRAINT_FOREIGNKEY
	));

	Ok(())
}

#[tokio::test]
async fn test_model_chat_bmc_get_and_update_missing_row() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(None).await?;
	let id = Id::from(Uuid::now_v7());

	// -- Exec
	let missing = ChatBmc::get(&mm, id).await;
	let count = ChatBmc::update(
		&mm,
		id,
		ChatForUpdate {
			title: Some("Missing".into()),
			..Default::default()
		},
	)
	.await?;

	// -- Check
	assert!(matches!(missing, Err(Error::Custom(message)) if message == format!("Chat {id} not found")));
	assert_eq!(count, 0);

	Ok(())
}

#[tokio::test]
async fn test_model_message_bmc_list_for_chat_order_and_limit() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(None).await?;
	let chat_id = create_chat(&mm, "Selected").await?;
	let other_chat_id = create_chat(&mm, "Other").await?;
	let mut ids = [Id::from(Uuid::now_v7()), Id::from(Uuid::now_v7()), Id::from(Uuid::now_v7())];
	ids.sort_unstable();
	let [later, first, second] = ids;
	let same_time = EpochUs::from(100);
	for (id, parent, ctime) in [
		(second, chat_id, same_time),
		(Id::from(Uuid::now_v7()), other_chat_id, same_time),
		(later, chat_id, EpochUs::from(101)),
		(first, chat_id, same_time),
	] {
		mm.db()
			.exec(
				"INSERT INTO message (id, chat_id, ctime, mtime, author, content)
				 VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
				(id, parent, ctime, Author::User, "Fixture"),
			)
			.await?;
	}

	// -- Exec
	let all = MessageBmc::list_for_chat(&mm, chat_id, None).await?;
	let limited = MessageBmc::list_for_chat(&mm, chat_id, Some(1)).await?;
	let empty = MessageBmc::list_for_chat(&mm, chat_id, Some(0)).await?;

	// -- Check
	let actual_ids: Vec<_> = all.iter().map(|message| message.id).collect();
	assert_eq!(actual_ids, [first, second, later]);
	assert_eq!(limited.len(), 1);
	assert_eq!(limited.first().ok_or("Should return one message")?.id, first);
	assert!(empty.is_empty());

	Ok(())
}

#[tokio::test]
async fn test_model_bmc_update_empty_patch_leaves_rows_unchanged() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(None).await?;
	let chat_id = create_chat(&mm, "Original").await?;
	let message_id = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::User,
			content: "Original message".into(),
		},
	)
	.await?;
	let chat_before = ChatBmc::get(&mm, chat_id).await?;
	let message_before = MessageBmc::get(&mm, message_id).await?;

	// -- Exec
	let chat_count = ChatBmc::update(&mm, chat_id, ChatForUpdate::default()).await?;
	let message_count = MessageBmc::update(&mm, message_id, MessageForUpdate::default()).await?;
	let chat_after = ChatBmc::get(&mm, chat_id).await?;
	let message_after = MessageBmc::get(&mm, message_id).await?;

	// -- Check
	assert_eq!(chat_count, 0);
	assert_eq!(message_count, 0);
	assert_eq!(chat_after.title, chat_before.title);
	assert_eq!(chat_after.mtime, chat_before.mtime);
	assert_eq!(message_after.content, message_before.content);
	assert_eq!(message_after.mtime, message_before.mtime);

	Ok(())
}

#[test]
fn test_model_author_sqlite_value_preserves_stored_labels() -> Result<()> {
	// -- Setup & Fixtures
	let conn = rusqlite::Connection::open_in_memory()?;

	// -- Exec & Check
	for (author, label) in [(Author::User, "user"), (Author::Ai, "ai")] {
		let encoded: String = conn.query_row("SELECT ?1", [author], |row| row.get(0))?;
		let decoded: Author = conn.query_row("SELECT ?1", [label], |row| row.get(0))?;
		assert_eq!(encoded, label);
		assert_eq!(decoded, author);
	}

	Ok(())
}

// -- Test Support

async fn create_chat(mm: &ModelManager, title: &str) -> Result<Id> {
	let id = ChatBmc::create(
		mm,
		ChatForCreate {
			title: title.into(),
			description: None,
		},
	)
	.await?;
	Ok(id)
}
