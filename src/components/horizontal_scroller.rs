use leptos::prelude::*;

#[component]
pub fn HorizontalScroller(
    children: Children,
    #[prop(optional)] animate: Option<String>,
) -> impl IntoView {
    view! {
        <div class="relative group">
            <div class="overflow-x-auto scrollbar-hide px-8 pb-4">
                <div class="flex gap-4" data-animate=animate.unwrap_or_default()>
                    {children()}
                </div>
            </div>
        </div>
    }
}
