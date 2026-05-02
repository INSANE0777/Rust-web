use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="bg-steam-surface border-t border-white/10 px-8 py-12 mt-16">
            <div class="max-w-6xl mx-auto grid grid-cols-3 gap-8">
                <div>
                    <h3 class="text-white font-bold mb-4">"About Steam"</h3>
                    <p class="text-steam-text-secondary text-sm">"The ultimate destination for playing, discussing, and creating games."</p>
                </div>
                <div>
                    <h3 class="text-white font-bold mb-4">"Quick Links"</h3>
                    <ul class="text-steam-text-secondary text-sm space-y-2">
                        <li>"About"</li>
                        <li>"Jobs"</li>
                        <li>"Steamworks"</li>
                    </ul>
                </div>
                <div>
                    <h3 class="text-white font-bold mb-4">"Community"</h3>
                    <ul class="text-steam-text-secondary text-sm space-y-2">
                        <li>"Discussions"</li>
                        <li>"Workshop"</li>
                        <li>"Market"</li>
                    </ul>
                </div>
            </div>
            <div class="text-center text-steam-text-muted text-xs mt-8">"© 2026 Valve Corporation. All rights reserved."</div>
        </footer>
    }
}
