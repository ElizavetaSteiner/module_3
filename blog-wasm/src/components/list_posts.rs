use leptos::{Callable, Callback, For, IntoView, RwSignal, SignalGet, SignalSet, component, view};

use crate::{http::delete_post, models::PostResponse};

#[component]
pub fn ListPosts(
    posts: RwSignal<Vec<PostResponse>>,
    token: RwSignal<Option<String>>,
    current_user_id: RwSignal<Option<i64>>,
    error: RwSignal<Option<String>>,
    on_reload: Callback<()>,
    on_edit: Callback<PostResponse>,
) -> impl IntoView {
    view! {
        <section>
            <h2>"Последние посты"</h2>

            <For
                each=move || posts.get()
                key=|post: &PostResponse| (post.id, post.updated_at.clone())
                children=move |post| {
                    let post_id = post.id;
                    let author_id = post.author_id;
                    let post_for_edit = post.clone();

                    let on_edit = on_edit.clone();
                    let on_reload = on_reload.clone();

                    view! {
                        <article class="post">
                            <h3>{post.title}</h3>
                            <p>{post.content}</p>

                            {move || {
                                let can_modify = current_user_id.get() == Some(author_id);

                                if can_modify {
                                    let post_for_edit = post_for_edit.clone();
                                    let on_edit = on_edit.clone();
                                    let on_reload = on_reload.clone();

                                    Some(view! {
                                        <div class="post-actions">
                                            <button
                                                on:click=move |_: leptos::ev::MouseEvent| {
                                                    on_edit.call(post_for_edit.clone());
                                                }
                                            >
                                                "Редактировать"
                                            </button>

                                            <button
                                                on:click=move |_: leptos::ev::MouseEvent| {
                                                    let Some(jwt) = token.get() else {
                                                        error.set(Some("Нужно войти в систему".into()));
                                                        return;
                                                    };

                                                    let on_reload = on_reload.clone();

                                                    leptos::spawn_local(async move {
                                                        match delete_post(&jwt, post_id).await {
                                                            Ok(_) => on_reload.call(()),
                                                            Err(e) => error.set(Some(e.to_string())),
                                                        }
                                                    });
                                                }
                                            >
                                                "Удалить"
                                            </button>
                                        </div>
                                    })
                                } else {
                                    None
                                }
                            }}
                        </article>
                    }
                }
            />
        </section>
    }
}