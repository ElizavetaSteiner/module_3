use gloo_storage::{LocalStorage, Storage};
use leptos::{
    Callable, Callback, IntoView, RwSignal, Show, SignalGet, SignalSet, SignalUpdate, component, ev, view, window
};

use crate::{
    components::{
        Modal, list_posts::ListPosts, pagination::Pagination,
        forms::{CreatePostForm, EditPostForm, LoginForm, RegisterForm}
    },
    http::list_posts, models::{ListPostsQuery, PostResponse}
};

fn query_param_u64(name: &str, default: u64) -> u64 {
    let search = window()
        .location()
        .search()
        .unwrap_or_default();

    let params = web_sys::UrlSearchParams::new_with_str(&search)
        .ok();

    params
        .and_then(|p| p.get(name))
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(default)
}

#[component]
pub fn App() -> impl IntoView {
    let token = RwSignal::new(LocalStorage::get::<String>("jwt").ok());
    let current_user_id = RwSignal::new(LocalStorage::get::<i64>("user_id").ok());

    let posts = RwSignal::new(Vec::<PostResponse>::new());
    let editing_post: RwSignal<Option<PostResponse>> = RwSignal::new(None::<PostResponse>);

    let total = RwSignal::new(0_u64);
    let server_limit = RwSignal::new(10_u64);
    let server_offset = RwSignal::new(0_u64);

    let limit = RwSignal::new(query_param_u64("limit", 10));
    let offset = RwSignal::new(query_param_u64("offset", 0));

    let modal: RwSignal<Option<Modal>> = RwSignal::new(None::<Modal>);
    let error: RwSignal<Option<String>> = RwSignal::new(None::<String>);

    let load_posts: Callback<()> = {
        Callback::new(move |_: ()| {
            leptos::spawn_local(async move {
                let query = ListPostsQuery {
                    limit: limit.get(),
                    offset: offset.get(),
                };
                match list_posts(query).await {
                    Ok(data) => {
                        posts.set(data.posts);

                        server_limit.set(data.limit);
                        server_offset.set(data.offset);
                        total.set(data.total);
                    },
                    Err(e) => error.set(Some(e)),
                }
            });
        })
    };

    load_posts.call(());

    let logout = move |_: ev::MouseEvent| {
        LocalStorage::delete("jwt");
        LocalStorage::delete("user_id");
        token.set(None);
        current_user_id.set(None);
    };

    let on_edit: Callback<PostResponse> = Callback::new(move |post: PostResponse| {
        let Some(user_id) = current_user_id.get() else {
            error.set(Some("Нужно войти в систему".into()));
            return;
        };
        if post.author_id != user_id {
            error.set(Some("Вы не можете редактировать чужой пост".into()));
            return;
        }
        editing_post.set(Some(post));
        modal.set(Some(Modal::EditPost));
    });
    let on_post_updated: Callback<PostResponse> = Callback::new(move |updated_post: PostResponse| {
        posts.update(|items| {
            if let Some(existing) = items.iter_mut().find(|post| post.id == updated_post.id) {
                *existing = updated_post;
            }
        });
        load_posts.call(());
    });

    view! {
        <div class="app">
            <header class="header">
                <div>
                    <h1>"Blog"</h1>
                </div>

                <div class="actions">
                    {move || {
                        if token.get().is_none() {
                            view! {
                                <>
                                    <button on:click=move |_: ev::MouseEvent| {
                                        modal.set(Some(Modal::Register));
                                    }>
                                        "Регистрация"
                                    </button>

                                    <button on:click=move |_: ev::MouseEvent| {
                                        modal.set(Some(Modal::Login));
                                    }>
                                        "Вход"
                                    </button>
                                </>
                            }
                        } else {
                            view! {
                                <>
                                    <button on:click=move |_: ev::MouseEvent| {
                                        modal.set(Some(Modal::CreatePost));
                                    }>
                                        "Новый пост"
                                    </button>

                                    <button on:click=logout>
                                        "Выйти"
                                    </button>
                                </>
                            }
                        }
                    }}
                </div>
            </header>

            {move || error.get().map(|message| view! {
                <div class="error">{message}</div>
            })}

            <ListPosts
                posts=posts
                token=token
                current_user_id=current_user_id
                error=error
                on_reload=load_posts.clone()
                on_edit=on_edit
            />
            <Pagination
                limit=limit
                offset=offset
                total=total
                on_change=load_posts.clone()
            />

            
            <Show when=move || modal.get().is_some()>
                <div class="modal-backdrop">
                    <div class="modal-window">
                        <button
                            class="modal-close"
                            on:click=move |_| modal.set(None)
                        >
                            "×"
                        </button>

                        {move || -> Option<_> {
                            (modal.get() == Some(Modal::Register)).then(||{
                                view! {
                                    <RegisterForm
                                        modal=modal
                                        error=error
                                    />
                                }
                            })
                        }}

                        {move || {
                            (modal.get() == Some(Modal::Login)).then(|| {
                                view! {
                                    <LoginForm
                                        token=token
                                        modal=modal
                                        error=error
                                        current_user_id=current_user_id
                                    />
                                }
                            })
                        }}

                        {move || {
                            (modal.get() == Some(Modal::CreatePost)).then(|| {
                                view! {
                                    <CreatePostForm
                                        token=token
                                        modal=modal
                                        error=error
                                        on_created=load_posts.clone()
                                    />
                                }
                            })
                        }}

                        {move || {
                            (modal.get() == Some(Modal::EditPost)).then(|| {
                                editing_post.get().map(|post| {
                                    view! {
                                        <EditPostForm
                                            token=token
                                            modal=modal
                                            error=error
                                            post=post
                                            on_updated=on_post_updated
                                        />
                                    }
                                })
                            })
                        }}
                    </div>
                </div>
            </Show>
            
        </div>
    }
}