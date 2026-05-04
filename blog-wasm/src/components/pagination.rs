use leptos::{Callable, Callback, IntoView, RwSignal, SignalGet, SignalSet, component, view};

#[component]
pub fn Pagination(
    limit: RwSignal<u64>,
    offset: RwSignal<u64>,
    total: RwSignal<u64>,
    on_change: Callback<()>,
) -> impl IntoView {
    let page = move || offset.get() / limit.get() + 1;
    let has_prev = move || offset.get() > 0;
    let has_next = move || offset.get() + limit.get() < total.get();

    view! {
        <div class="pagination">
            <button
                disabled=move || !has_prev()
                on:click=move |_| {
                    offset.set(offset.get().saturating_sub(limit.get()));
                    on_change.call(());
                }
            >
                "Назад"
            </button>

            <span>
                "Страница "
                {page}
                " / "
                {move || (total.get() + limit.get() - 1) / limit.get()}
            </span>

            <button
                disabled=move || !has_next()
                on:click=move |_| {
                    offset.set(offset.get() + limit.get());
                    on_change.call(());
                }
            >
                "Вперёд"
            </button>
        </div>
    }
}