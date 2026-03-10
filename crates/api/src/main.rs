pub mod config;

use dotenvy::dotenv;

#[tokio::main]
async fn main() {
    async fn main() {
        dotenv().ok();

        let config = Config::from_env();
        println!("{:#?}", config.database_url);
    }
}
