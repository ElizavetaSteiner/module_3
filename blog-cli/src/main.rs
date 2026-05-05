use std::{fs, path::Path};

use anyhow::Ok;
use blog_client::{BlogClient, Transport};
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "blog-cli", about = "CLI client for blog-server", version)]
pub struct Cli {
    #[arg(long)]
    pub grpc: bool,

    #[arg(long)]
    pub server: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Register {
        #[arg(long)]
        username: String,

        #[arg(long)]
        email: String,

        #[arg(long)]
        password: String
    },
    Login {
        #[arg(long)]
        username: String,

        #[arg(long)]
        password: String
    },
    Create {
        #[arg(long)]
        title: String,

        #[arg(long)]
        content: String,
    },
    Get {
        #[arg(long)]
        id: i64,
    },
    Update {
        #[arg(long)]
        id: i64,

        #[arg(long)]
        title: String,

        #[arg(long)]
        content: String,
    },
    Delete {
        #[arg(long)]
        id: i64,
    },
    List {
        #[arg(long, default_value_t = 10)]
        limit: u64,

        #[arg(long, default_value_t = 0)]
        offset: u64,
    },
}

const DEFAULT_HTTP_SERVER_URL: &str = "http://localhost:8080";
const DEFAULT_GRPC_SERVER_URL: &str = "http://localhost:50051";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let server_addr = match cli.server {
        Some(addr) => addr,
        None => {
            if cli.grpc { DEFAULT_GRPC_SERVER_URL.to_string() } else { DEFAULT_HTTP_SERVER_URL.to_string() }
        }
    };
    let transport = {
        if cli.grpc { Transport::Grpc(server_addr) } else { Transport::Http(server_addr) }
    };

    let mut client = BlogClient::new(transport).await?;

    match cli.command {
        Commands::Register { username, email, password } => {
            let res = client.register(username, email, password).await?;
            save_token(&res.token)?;
            println!("registered user:");
            println!("{}", serde_json::to_string_pretty(&res)?);
        }
        Commands::Login { username, password } => {
            let res = client.login(username, password).await?;
            save_token(&res.token)?;
            println!("logged in:");
            println!("{}", serde_json::to_string_pretty(&res)?);
        }
        Commands::Create { title, content } => {
            let token = load_token()?;
            client.set_token(token).await;
            let post = client.create_post(title, content).await?;
            println!("post created:");
            println!("{}", serde_json::to_string_pretty(&post)?);
        }
        Commands::Get { id } => {
            let post = client.get_post(id).await?;
            println!("{}", serde_json::to_string_pretty(&post)?);
        }
        Commands::Update { id, title, content } => {
            let token = load_token()?;
            client.set_token(token).await;
            let post = client.update_post(id, title, content).await?;
            println!("post updated:");
            println!("{}", serde_json::to_string_pretty(&post)?);
        }
        Commands::Delete { id } => {
            let token = load_token()?;
            client.set_token(token).await;
            client.delete_post(id).await?;
            println!("post {id} deleted");
        }
        Commands::List { limit, offset } => {
            let res = client.list_posts(limit, offset).await?;
            println!("{}", serde_json::to_string_pretty(&res)?);
        }
    };
    Ok(())
}

fn save_token(token: &str) -> anyhow::Result<()> {
    let path = Path::new(".blog_token");
    fs::write(path, token)?;
    Ok(())
}

fn load_token() -> anyhow::Result<String> {
    let token = std::fs::read_to_string(".blog_token")?;
    Ok(token.trim().to_string())
}
