use leptos::prelude::*;

#[component]
pub fn PriceDisplay(
    price: f64,
    discount_percent: Option<u8>,
    is_free: bool,
) -> impl IntoView {
    if is_free {
        return view! {
            <span class="text-steam-green-bright font-bold text-lg">"Free"</span>
        }.into_any();
    }

    match discount_percent {
        Some(pct) => {
            let sale = price * (1.0 - pct as f64 / 100.0);
            view! {
                <div class="flex items-center gap-2">
                    <span class="bg-steam-green text-white text-xs font-bold px-2 py-0.5 rounded">
                        {format!("-{}%", pct)}
                    </span>
                    <span class="text-steam-text-muted line-through text-sm">
                        {format!("${:.2}", price)}
                    </span>
                    <span class="text-steam-green-bright font-bold">
                        {format!("${:.2}", sale)}
                    </span>
                </div>
            }.into_any()
        }
        None => {
            view! {
                <span class="text-steam-text-primary font-medium">
                    {format!("${:.2}", price)}
                </span>
            }.into_any()
        }
    }
}
