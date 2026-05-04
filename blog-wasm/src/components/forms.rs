use gloo_storage::{LocalStorage, Storage};
use leptos::{Callable, Callback, IntoView, RwSignal, SignalGet, SignalSet, component, event_target_value, view};

use crate::{components::Modal, http::{create_post, login, register, update_post}, models::{LoginRequest, PostRequest, PostResponse, RegisterRequest}};

#[component]
pub fn RegisterForm(
    modal: RwSignal<Option<Modal>>,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    let username = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();

        if username.get().is_empty() || email.get().is_empty() || password.get().is_empty() {
            error.set(Some("Заполните все поля регистрации".into()));
            return;
        }

        leptos::spawn_local(async move {
            let data = RegisterRequest {
                username: username.get(),
                email: email.get(),
                password: password.get(),
            };

            match register(data).await {
                Ok(_) => {
                    modal.set(None);
                    error.set(Some("Регистрация успешна. Теперь войдите.".into()));
                }
                Err(e) => error.set(Some(e)),
            }
        });
    };

    view! {
        <div>
        <h2>"Регистрация"</h2>

        <form on:submit=on_submit>
            <input
                placeholder="username"
                on:input=move |ev| username.set(event_target_value(&ev))
            />

            <input
                placeholder="email"
                on:input=move |ev| email.set(event_target_value(&ev))
            />

            <input
                type="password"
                placeholder="password"
                on:input=move |ev| password.set(event_target_value(&ev))
            />

            <button type="submit">"Зарегистрироваться"</button>
        </form>
        </div>
    }
}


#[component]
pub fn LoginForm(
    token: RwSignal<Option<String>>,
    current_user_id: RwSignal<Option<i64>>,
    modal: RwSignal<Option<Modal>>,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();

        if username.get().is_empty() || password.get().is_empty() {
            error.set(Some("Введите username и password".into()));
            return;
        }

        leptos::spawn_local(async move {
            let data = LoginRequest {
                username: username.get(),
                password: password.get(),
            };

            match login(data).await {
                Ok(auth) => {
                    let _ = LocalStorage::set("jwt", &auth.token);
                    let _ = LocalStorage::set("user_id", auth.user.id);
                    token.set(Some(auth.token));
                    current_user_id.set(Some(auth.user.id));
                    modal.set(None);
                    error.set(None);
                }
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };

    view! {
        <h2>"Вход"</h2>

        {move || error.get().map(|e| view! {
            <div class="error">{e}</div>
        })}

        <form on:submit=on_submit>
            <input
                placeholder="username"
                on:input=move |ev| username.set(event_target_value(&ev))
            />

            <input
                type="password"
                placeholder="password"
                on:input=move |ev| password.set(event_target_value(&ev))
            />

            <button type="submit">"Войти"</button>
        </form>
    }
}


#[component]
pub fn CreatePostForm(
    token: RwSignal<Option<String>>,
    modal: RwSignal<Option<Modal>>,
    error: RwSignal<Option<String>>,
    on_created: Callback<()>,
) -> impl IntoView {
    let title = RwSignal::new(String::new());
    let content = RwSignal::new(String::new());

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();

        if title.get().is_empty() || content.get().is_empty() {
            error.set(Some("Заголовок и содержание не должны быть пустыми".into()));
            return;
        }

        let Some(jwt) = token.get() else {
            error.set(Some("Нужно войти в систему".into()));
            return;
        };

        leptos::spawn_local(async move {
            let data = PostRequest {
                title: title.get(),
                content: content.get(),
            };

            match create_post(&jwt, data).await {
                Ok(_) => {
                    modal.set(None);
                    on_created.call(());
                    error.set(None);
                }
                Err(e) => error.set(Some(e.to_string())),
            }
        });
    };

    view! {
        <h2>"Создать пост"</h2>

        {move || error.get().map(|e| view! {
            <div class="error">{e}</div>
        })}

        <form on:submit=on_submit>
            <input
                placeholder="Заголовок"
                on:input=move |ev| title.set(event_target_value(&ev))
            />

            <textarea
                placeholder="Содержание"
                on:input=move |ev| content.set(event_target_value(&ev))
            />

            <button type="submit">"Создать"</button>
        </form>
    }
}


#[component]
pub fn EditPostForm(
    token: RwSignal<Option<String>>,
    modal: RwSignal<Option<Modal>>,
    error: RwSignal<Option<String>>,
    post: PostResponse,
    on_updated: Callback<PostResponse>,
) -> impl IntoView {
    let title = RwSignal::new(post.title.clone());
    let content = RwSignal::new(post.content.clone());

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();

        if title.get().is_empty() || content.get().is_empty() {
            error.set(Some("Заголовок и содержание не должны быть пустыми".into()));
            return;
        }

        let Some(jwt) = token.get() else {
            error.set(Some("Нужно войти в систему".into()));
            return;
        };

        let id = post.id;

        leptos::spawn_local(async move {
            let data = PostRequest {
                title: title.get(),
                content: content.get(),
            };
            match update_post(&jwt, id, data).await {
                Ok(updated_post) => {
                    on_updated.call(updated_post);
                    modal.set(None);
                    error.set(None);
                }
                Err(e) => error.set(Some(e)),
            }
        });
    };

    view! {
        <h2>"Редактировать пост"</h2>

        {move || error.get().map(|e| view! {
            <div class="error">{e}</div>
        })}

        <form on:submit=on_submit>
            <input
                prop:value=move || title.get()
                on:input=move |ev| title.set(event_target_value(&ev))
            />

            <textarea
                prop:value=move || content.get()
                on:input=move |ev| content.set(event_target_value(&ev))
            />

            <button type="submit">
                "Сохранить"
            </button>
        </form>
    }
}