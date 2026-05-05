pub mod forms;
pub mod list_posts;
pub mod pagination;

#[derive(Debug, Clone, Copy, PartialEq)]
// enum для управления открытым окном
pub enum Modal {
    Register,
    Login,
    CreatePost,
    EditPost,
}