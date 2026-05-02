use leptos::prelude::*;

#[component]
pub fn HorizontalScroller(children: Children) -> impl IntoView {
    view! {
        <div class="relative group">
            <div class="overflow-x-auto scrollbar-hide px-8 pb-4">
                <div class="flex gap-4">
                    {children()}
                </div>
            </div>
        </div>
    }
}
