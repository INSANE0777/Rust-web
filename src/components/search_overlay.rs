use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::icons::*;
use crate::data::model::GameSummary;

#[component]
pub fn SearchOverlay(
    is_open: ReadSignal<bool>,
    set_is_open: WriteSignal<bool>,
) -> impl IntoView {
    let (query, set_query) = signal(String::new());

    let search_action = Action::new(move |query: &String| {
        let query = query.clone();
        async move {
            crate::server::functions::search_games(query).await
        }
    });

    Effect::new(move |_| {
        let q = query.get();
        if q.len() >= 2 {
            search_action.dispatch(q);
        }
    });

    view! {
        <div
            class="fixed inset-0 z-50 transition-all duration-300"
            class:opacity-100=is_open
            class:opacity-0=move || !is_open.get()
            class:pointer-events-auto=is_open
            class:pointer-events-none=move || !is_open.get()
        >
            // Backdrop
            <div
                class="absolute inset-0 bg-black/60 backdrop-blur-sm"
                on:click=move |_| set_is_open.set(false)
            />

            // Search panel
            <div class="relative max-w-3xl mx-auto mt-20 glass rounded-xl overflow-hidden">
                <div class="flex items-center gap-3 px-6 py-4 border-b border-white/10">
                    <span class="text-steam-text-secondary"><IconSearch class="w-5 h-5 text-steam-text-secondary".to_string() /></span>
                    <input
                        type="text"
                        class="flex-1 bg-transparent text-white text-lg outline-none placeholder-steam-text-muted"
                        placeholder="Search games, genres, or developers..."
                        prop:value=query
                        on:input=move |ev| set_query.set(event_target_value(&ev))
                    />
                    <button
                        class="text-steam-text-secondary hover:text-white"
                        on:click=move |_| set_is_open.set(false)
                    >
                        <IconClose class="w-4 h-4".to_string() />
                    </button>
                </div>
                <div class="max-h-96 overflow-y-auto p-4">
                    {move || {
                        let results: Vec<GameSummary> = search_action
                            .value()
                            .get()
                            .and_then(|r| r.ok())
                            .unwrap_or_default();

                        if results.is_empty() && query.get().len() >= 2 {
                            view! { <p class="text-steam-text-muted text-center py-8">"No results found"</p> }.into_any()
                        } else if results.is_empty() {
                            view! { <p class="text-steam-text-muted text-center py-8">"Type to search..."</p> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-2">
                                    {results.into_iter().map(|game| {
                                        let slug = game.slug.clone();
                                        let title = game.title.clone();
                                        let capsule = game.small_capsule.clone();
                                        let tag = game.tags.first().cloned().unwrap_or_default();
                                        let close = set_is_open.clone();
                                        view! {
                                            <A href=format!("/game/{}", slug)>
                                                <div
                                                    class="flex items-center gap-3 p-2 rounded hover:bg-steam-elevated transition-colors"
                                                    on:click=move |_| close.set(false)
                                                >
                                                    <img src=capsule alt=title.clone() class="w-16 h-6 object-cover rounded" />
                                                    <div class="flex-1">
                                                        <span class="text-white text-sm">{title}</span>
                                                        <span class="text-steam-text-muted text-xs ml-2">
                                                            {tag}
                                                        </span>
                                                    </div>
                                                </div>
                                            </A>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </div>
    }
}
