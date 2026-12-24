mod block;
mod chunk;
mod game;
mod inventory;
mod level;
mod player;
mod server;

fn main() -> std::io::Result<()> {
    server::run(game::Game::new(), "127.0.0.1:8080")
}
