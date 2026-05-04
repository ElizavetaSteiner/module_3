pub mod forms;
pub mod list_posts;
pub mod pagination;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Modal {
    Register,
    Login,
    CreatePost,
    EditPost,
}