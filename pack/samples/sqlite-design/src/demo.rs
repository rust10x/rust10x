use crate::model::{
	Author, ChatBmc, ChatForCreate, ChatForUpdate, MessageBmc, MessageForCreate, MessageForUpdate, ModelManager, Result,
};

pub async fn run() -> Result<()> {
	let mm = ModelManager::new(None).await?;
	let chat_id = ChatBmc::create(
		&mm,
		ChatForCreate {
			title: "SQLite notes".into(),
			description: Some("A chat stored in memory".into()),
		},
	)
	.await?;
	let message_id = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::User,
			content: "Hello!".into(),
		},
	)
	.await?;

	ChatBmc::update(
		&mm,
		chat_id,
		ChatForUpdate {
			title: Some("SQLite demo".into()),
			..Default::default()
		},
	)
	.await?;
	MessageBmc::update(
		&mm,
		message_id,
		MessageForUpdate {
			content: Some("Hello from SQLite!".into()),
		},
	)
	.await?;

	let chat = ChatBmc::get(&mm, chat_id).await?;
	println!("{} ({})", chat.title, chat.id);
	if let Some(description) = chat.description {
		println!("{description}");
	}
	println!("Created: {}, modified: {}", chat.ctime, chat.mtime);

	let first_message = MessageBmc::get(&mm, message_id).await?;
	println!("Message {} created at {}", first_message.id, first_message.ctime);
	for message in MessageBmc::list_for_chat(&mm, chat_id, None).await? {
		println!(
			"{:?} (chat {}, modified {}): {}",
			message.author, message.chat_id, message.mtime, message.content
		);
	}

	Ok(())
}
