pub mod assemble;
pub mod cli;
pub mod hyphen;
pub mod pages;
pub mod prepare;
pub mod render;
pub mod resolve;
pub mod source;
pub mod tables;
pub mod verify;

pub type Result<T> = std::result::Result<T, String>;
