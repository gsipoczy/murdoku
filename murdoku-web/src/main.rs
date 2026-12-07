#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use std::sync::{Arc, Mutex};
    use axum::Router;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use tower_http::services::ServeDir;

    use murdoku::mods::context::setting::Setting;
    use murdoku_web::app::{shell, App};
    use murdoku_web::state::ServerState;

    use axum::routing::post;
    use leptos_axum::handle_server_fns_with_context;

    // Load settings.yaml from parent `murdoku/` directory (or current dir)
    let settings_template = Setting::init();

    let server_state = Arc::new(Mutex::new(ServerState {
        settings_template,
        current_game: None,
        current_solution: None,
    }));

    let shared_state_ssr = server_state.clone();
    let shared_state_api = server_state.clone();

    let conf = get_configuration(None).unwrap();
    let addr = conf.leptos_options.site_addr;
    let leptos_options = conf.leptos_options;
    let routes = generate_route_list(App);

    let shared_state = server_state.clone();
    let app = Router::new()
        // Serve cached pixel-art sprites from `../assets` (or `./assets`)
        .nest_service("/assets", ServeDir::new("assets"))
        .route(
            "/api/*fn_name",
            post(move |req| {
                let st = shared_state_api.clone();
                handle_server_fns_with_context(
                    move || provide_context(st.clone()),
                    req,
                )
            }),
        )
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || provide_context(shared_state.clone()),
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options);

    println!("Murdoku WebUI listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service()).await.unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {}
