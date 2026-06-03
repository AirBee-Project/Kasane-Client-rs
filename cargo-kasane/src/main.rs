use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "cargo")]
#[command(bin_name = "cargo")]
pub struct CargoCli {
    #[command(subcommand)]
    pub top_command: TopCommand,
}

#[derive(Subcommand, Debug)]
pub enum TopCommand {
    Kasane(KasaneArgs),
}

#[derive(Args, Debug)]
pub struct KasaneArgs {
    #[arg(long, global = true, env = "KASANE_DB_URL")]
    pub db_url: Option<String>,

    #[arg(long, global = true, env = "KASANE_READ_KEY")]
    pub read_key: Option<String>,

    #[arg(long, global = true, env = "KASANE_WRITE_KEY")]
    pub write_key: Option<String>,

    #[command(subcommand)]
    pub action: Actions,
}

#[derive(Subcommand, Debug)]
pub enum Actions {
    #[command(subcommand)]
    Db(DbCommands),
    Generate,
}

#[derive(Subcommand, Debug)]
pub enum DbCommands {
    Push,
    Pull,
}

fn main() {

    //まず接続先の情報が正しいかを確認する
}
