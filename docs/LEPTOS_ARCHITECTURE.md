# Leptos SSR Architecture for Iron Framework

## Overview

This document defines the comprehensive Server-Side Rendering (SSR) architecture for Iron using Leptos 0.6, integrated with Axum 0.7 and the existing file-based routing system. The architecture prioritizes type safety, performance, and Next.js-like developer experience while maintaining zero-cost abstractions.

## Table of Contents

1. [SSR Architecture Design](#1-ssr-architecture-design)
2. [Server Functions Pattern](#2-server-functions-pattern)
3. [Routing Integration](#3-routing-integration)
4. [Component Architecture](#4-component-architecture)
5. [Performance Optimization](#5-performance-optimization)
6. [Build System](#6-build-system)
7. [Implementation Roadmap](#7-implementation-roadmap)

---

## 1. SSR Architecture Design

### 1.1 Leptos-Axum Integration

**Architecture Overview:**

```
┌─────────────────────────────────────────────────────┐
│                  HTTP Request                        │
└─────────────────┬───────────────────────────────────┘
                  │
         ┌────────▼─────────┐
         │  Axum Router     │ ← File-based routing
         │  (Tower Layer)   │    discovery
         └────────┬─────────┘
                  │
      ┌───────────┴───────────┐
      │                       │
┌─────▼──────┐      ┌────────▼─────────┐
│ Static     │      │ Leptos Handler   │
│ Assets     │      │ (SSR Middleware) │
└────────────┘      └────────┬─────────┘
                             │
                   ┌─────────▼──────────┐
                   │ Leptos SSR Engine  │
                   │ - Server Functions │
                   │ - Component Render │
                   │ - State Extraction │
                   └─────────┬──────────┘
                             │
                   ┌─────────▼──────────┐
                   │ HTML + Hydration   │
                   │ Script + State     │
                   └────────────────────┘
```

**Core Integration Points:**

```rust
// iron-core/src/ssr/mod.rs
use axum::{Router, routing::get, extract::State};
use leptos::*;
use leptos_axum::{generate_route_list, LeptosRoutes};

pub struct LeptosConfig {
    /// Output directory for client bundles
    pub output_dir: PathBuf,
    /// Site root for serving assets
    pub site_root: String,
    /// Environment (dev/prod)
    pub env: LeptosEnv,
    /// Reload port for HMR
    pub reload_port: u16,
}

pub enum LeptosEnv {
    Development,
    Production,
}

/// Core SSR handler integrating with Axum
pub fn create_ssr_router<F>(
    leptos_options: LeptosOptions,
    app_fn: F,
) -> Router
where
    F: Fn() -> View + Clone + Send + 'static,
{
    let routes = generate_route_list(app_fn.clone());

    Router::new()
        .leptos_routes(&leptos_options, routes, app_fn.clone())
        .fallback(file_and_error_handler)
        .with_state(leptos_options)
}
```

### 1.2 Server-Side Rendering Flow

**Request Lifecycle:**

```
1. HTTP Request → Axum Router
   ├─ Match file-based route → Extract params
   └─ Route to Leptos handler

2. Leptos SSR Handler
   ├─ Create reactive scope
   ├─ Execute server functions (if any)
   ├─ Render component tree to HTML
   ├─ Extract reactive state
   └─ Serialize state for hydration

3. Response Generation
   ├─ Inject HTML into template
   ├─ Embed serialized state
   ├─ Add hydration script tags
   └─ Stream or buffer response

4. Client Hydration
   ├─ Load WASM bundle
   ├─ Deserialize server state
   ├─ Attach event listeners
   └─ Activate reactive system
```

**Implementation:**

```rust
// iron-core/src/ssr/render.rs
use leptos::*;
use leptos_axum::ResponseOptions;

/// SSR rendering context with database integration
pub struct SsrContext {
    /// Database pool for server functions
    pub db_pool: PgPool,
    /// Request metadata
    pub request_parts: RequestParts,
    /// Response options (status, headers)
    pub response_options: ResponseOptions,
}

/// Render Leptos app to HTML with context
pub async fn render_app<F>(
    app_fn: F,
    context: SsrContext,
) -> Result<String, RenderError>
where
    F: Fn() -> View + 'static,
{
    provide_context(context.db_pool.clone());
    provide_context(context.response_options.clone());

    // Render to string with streaming support
    let html = leptos_axum::render_app_to_stream_with_context(
        || {},
        app_fn,
        move || provide_context(context),
    )
    .await;

    Ok(html)
}
```

### 1.3 Client-Side Hydration Strategy

**Hydration Modes:**

1. **Full Page Hydration** - Default for initial page load
2. **Partial Hydration** - Islands architecture for static content
3. **Progressive Hydration** - Lazy hydrate components below fold

```rust
// iron-core/src/ssr/hydration.rs

/// Hydration strategy configuration
#[derive(Debug, Clone, Copy)]
pub enum HydrationMode {
    /// Hydrate entire page immediately
    Full,
    /// Hydrate only interactive islands
    Islands,
    /// Lazy hydrate based on viewport
    Progressive,
}

/// Mark component for selective hydration
#[component]
pub fn Island<F>(
    /// Component to hydrate
    children: ChildrenFn,
    /// Hydration trigger
    #[prop(optional)] trigger: HydrationTrigger,
) -> impl IntoView
where
    F: Fn() -> View + 'static,
{
    cfg_if! {
        if #[cfg(feature = "ssr")] {
            // Server: render with hydration marker
            view! {
                <div data-island data-trigger={trigger.to_string()}>
                    {children()}
                </div>
            }
        } else {
            // Client: normal rendering
            children()
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum HydrationTrigger {
    /// Hydrate immediately on page load
    Immediate,
    /// Hydrate when element enters viewport
    Visible,
    /// Hydrate on user interaction
    Interaction,
    /// Hydrate when browser is idle
    Idle,
}
```

### 1.4 Component Lifecycle (Server → Client)

**Lifecycle Phases:**

```rust
// iron-core/src/ssr/lifecycle.rs

/// Component lifecycle hooks
pub trait ComponentLifecycle {
    /// Server-only: Run before rendering
    fn before_ssr(&self) -> impl Future<Output = ()> {
        async {}
    }

    /// Server-only: Extract data for hydration
    fn extract_state(&self) -> Option<SerializableState> {
        None
    }

    /// Client-only: Hydrate from server state
    fn hydrate(&self, state: SerializableState) {
        // Default: no-op
    }

    /// Client-only: Run after hydration
    fn after_hydrate(&self) -> impl Future<Output = ()> {
        async {}
    }
}

/// Example usage in component
#[component]
pub fn DataComponent() -> impl IntoView {
    // Server: fetch data, serialize state
    // Client: deserialize, attach reactivity

    cfg_if! {
        if #[cfg(feature = "ssr")] {
            // Server-side data fetching
            let data = create_resource(
                || (),
                |_| async { fetch_server_data().await }
            );
        } else {
            // Client-side hydration from embedded state
            let initial_state = use_hydrated_state::<DataState>();
            let data = create_signal(initial_state);
        }
    }

    view! {
        <div>{move || data.get()}</div>
    }
}
```

### 1.5 State Management Approach

**Reactive State Architecture:**

```rust
// iron-core/src/ssr/state.rs
use leptos::*;
use serde::{Serialize, Deserialize};

/// Global application state
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppState {
    /// User session data
    pub session: Option<SessionState>,
    /// Router state
    pub router: RouterState,
    /// Feature flags
    pub features: FeatureFlags,
}

/// Provide app state in SSR context
pub fn provide_app_state(state: AppState) {
    provide_context(create_rw_signal(state));
}

/// Access app state from any component
pub fn use_app_state() -> RwSignal<AppState> {
    use_context::<RwSignal<AppState>>()
        .expect("AppState must be provided")
}

/// Serialize state for hydration
pub fn serialize_state<T: Serialize>(state: &T) -> Result<String, SerdeError> {
    serde_json::to_string(state)
}

/// Deserialize state on client
pub fn deserialize_state<T: for<'de> Deserialize<'de>>(
    json: &str
) -> Result<T, SerdeError> {
    serde_json::from_str(json)
}

/// Macro for creating SSR-safe signals
#[macro_export]
macro_rules! create_ssr_signal {
    ($initial:expr) => {
        cfg_if! {
            if #[cfg(feature = "ssr")] {
                // Server: create signal, will be serialized
                create_signal($initial)
            } else {
                // Client: hydrate from window state or use initial
                create_signal(
                    window()
                        .and_then(|w| w.get("__IRON_STATE__"))
                        .and_then(|s| serde_json::from_str(&s).ok())
                        .unwrap_or($initial)
                )
            }
        }
    };
}
```

---

## 2. Server Functions Pattern

### 2.1 Server Function Design Patterns

**Core Principles:**
- Type-safe client-server RPC
- Automatic serialization/deserialization
- Database integration via context
- Error propagation across boundary

```rust
// app/src/api/users.rs
use leptos::*;
use iron_core::db::Pool;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CreateUserInput {
    pub username: String,
    pub email: String,
    pub password: String,
}

/// Server function for creating users
#[server(CreateUser, "/api")]
pub async fn create_user(
    input: CreateUserInput
) -> Result<User, ServerFnError> {
    // Access database pool from context
    let pool = use_context::<Pool>()
        .ok_or_else(|| ServerFnError::ServerError(
            "Database pool not available".to_string()
        ))?;

    // Validate input
    validate_user_input(&input)?;

    // Hash password
    let password_hash = hash_password(&input.password)
        .map_err(|e| ServerFnError::ServerError(e.to_string()))?;

    // Insert user
    let user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (username, email, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, username, email
        "#,
        input.username,
        input.email,
        password_hash
    )
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))?;

    Ok(user)
}

/// Server function for fetching user by ID
#[server(GetUser, "/api")]
pub async fn get_user(id: i64) -> Result<Option<User>, ServerFnError> {
    let pool = use_context::<Pool>()
        .ok_or_else(|| ServerFnError::ServerError(
            "Database pool not available".to_string()
        ))?;

    let user = sqlx::query_as!(
        User,
        r#"
        SELECT id, username, email
        FROM users
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(&pool)
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))?;

    Ok(user)
}

/// Server function with authorization
#[server(UpdateUser, "/api")]
pub async fn update_user(
    id: i64,
    username: String,
) -> Result<User, ServerFnError> {
    let pool = use_context::<Pool>()?;

    // Get current user from session
    let current_user = use_context::<CurrentUser>()
        .ok_or_else(|| ServerFnError::ServerError(
            "Not authenticated".to_string()
        ))?;

    // Authorization check
    if current_user.id != id && !current_user.is_admin {
        return Err(ServerFnError::ServerError(
            "Unauthorized".to_string()
        ));
    }

    // Update user
    let user = sqlx::query_as!(
        User,
        r#"
        UPDATE users
        SET username = $1
        WHERE id = $2
        RETURNING id, username, email
        "#,
        username,
        id
    )
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::ServerError(e.to_string()))?;

    Ok(user)
}
```

### 2.2 Type-Safe Client-Server Communication

**Usage in Components:**

```rust
// app/src/components/user_form.rs
use leptos::*;
use crate::api::users::*;

#[component]
pub fn UserForm() -> impl IntoView {
    let (username, set_username) = create_signal(String::new());
    let (email, set_email) = create_signal(String::new());
    let (password, set_password) = create_signal(String::new());

    // Server action with automatic loading/error states
    let create_user_action = create_server_action::<CreateUser>();

    // Reactive loading state
    let pending = create_user_action.pending();
    let value = create_user_action.value();

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();

        let input = CreateUserInput {
            username: username.get(),
            email: email.get(),
            password: password.get(),
        };

        create_user_action.dispatch(input);
    };

    view! {
        <form on:submit=on_submit>
            <input
                type="text"
                placeholder="Username"
                prop:value=username
                on:input=move |ev| set_username(event_target_value(&ev))
            />

            <input
                type="email"
                placeholder="Email"
                prop:value=email
                on:input=move |ev| set_email(event_target_value(&ev))
            />

            <input
                type="password"
                placeholder="Password"
                prop:value=password
                on:input=move |ev| set_password(event_target_value(&ev))
            />

            <button
                type="submit"
                disabled=pending
            >
                {move || if pending() { "Creating..." } else { "Create User" }}
            </button>

            // Show result
            {move || {
                value().map(|result| {
                    match result {
                        Ok(user) => view! {
                            <p class="success">
                                "User created: " {user.username}
                            </p>
                        }.into_view(),
                        Err(e) => view! {
                            <p class="error">
                                "Error: " {e.to_string()}
                            </p>
                        }.into_view(),
                    }
                })
            }}
        </form>
    }
}
```

### 2.3 Database Integration with Server Functions

**Repository Pattern Integration:**

```rust
// iron-core/src/ssr/server_fn.rs
use leptos::*;
use crate::db::{Pool, Repository};

/// Provide database pool to server functions
pub fn provide_db_pool(pool: Pool) {
    provide_context(pool);
}

/// Access database pool in server functions
pub fn use_db_pool() -> Result<Pool, ServerFnError> {
    use_context::<Pool>()
        .ok_or_else(|| ServerFnError::ServerError(
            "Database pool not available".to_string()
        ))
}

/// Helper for repository pattern in server functions
pub async fn with_repository<T, F, Fut, R>(
    f: F
) -> Result<R, ServerFnError>
where
    F: FnOnce(T) -> Fut,
    Fut: Future<Output = Result<R, DbError>>,
    T: Repository + From<Pool>,
{
    let pool = use_db_pool()?;
    let repo = T::from(pool);

    f(repo)
        .await
        .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

// Example: Server function using repository
#[server(GetUserPosts, "/api")]
pub async fn get_user_posts(user_id: i64) -> Result<Vec<Post>, ServerFnError> {
    with_repository::<PostRepository, _, _, _>(|repo| async move {
        repo.find_by_user_id(user_id).await
    }).await
}
```

### 2.4 Error Handling Across Boundary

**Error Types:**

```rust
// iron-core/src/ssr/error.rs
use thiserror::Error;
use leptos::ServerFnError;

#[derive(Error, Debug, Clone, Serialize, Deserialize)]
pub enum AppError {
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Internal server error")]
    Internal,
}

impl From<AppError> for ServerFnError {
    fn from(err: AppError) -> Self {
        ServerFnError::ServerError(err.to_string())
    }
}

/// Error boundary component
#[component]
pub fn ErrorBoundary<F, E>(
    children: ChildrenFn,
    #[prop(optional)] fallback: F,
) -> impl IntoView
where
    F: Fn(E) -> View + 'static,
    E: Error + 'static,
{
    leptos::error_boundary::ErrorBoundary::new(children)
        .fallback(fallback)
}
```

### 2.5 Authentication/Authorization in Server Functions

**Session Management:**

```rust
// iron-core/src/auth/session.rs
use leptos::*;
use axum_extra::extract::cookie::{Cookie, CookieJar};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CurrentUser {
    pub id: i64,
    pub username: String,
    pub is_admin: bool,
}

/// Extract current user from session
pub fn use_current_user() -> Option<CurrentUser> {
    use_context::<CurrentUser>()
}

/// Require authenticated user
pub fn require_auth() -> Result<CurrentUser, ServerFnError> {
    use_current_user()
        .ok_or_else(|| ServerFnError::ServerError(
            "Authentication required".to_string()
        ))
}

/// Require admin user
pub fn require_admin() -> Result<CurrentUser, ServerFnError> {
    let user = require_auth()?;

    if !user.is_admin {
        return Err(ServerFnError::ServerError(
            "Admin access required".to_string()
        ));
    }

    Ok(user)
}

// Example protected server function
#[server(DeleteUser, "/api")]
pub async fn delete_user(id: i64) -> Result<(), ServerFnError> {
    let _admin = require_admin()?;
    let pool = use_db_pool()?;

    sqlx::query!("DELETE FROM users WHERE id = $1", id)
        .execute(&pool)
        .await
        .map_err(|e| ServerFnError::ServerError(e.to_string()))?;

    Ok(())
}
```

---

## 3. Routing Integration

### 3.1 File-Based Routing + Leptos Router Coordination

**Hybrid Routing Architecture:**

```
File System (Compile-time)         Leptos Router (Runtime)
─────────────────────────          ─────────────────────────
app/routes/
├─ index.rs              →         <Route path="/" ... />
├─ users/
│  ├─ [id].rs           →          <Route path="/users/:id" ... />
│  └─ new.rs            →          <Route path="/users/new" ... />
└─ api/
   └─ [...path].rs      →          Server functions only
```

**Implementation:**

```rust
// iron-macros/src/route.rs (Proc macro)
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

/// #[route] macro for file-based routes
#[proc_macro_attribute]
pub fn route(args: TokenStream, input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ItemFn);
    let fn_name = &input.sig.ident;

    // Generate Leptos route component
    let expanded = quote! {
        #[component]
        pub fn #fn_name() -> impl IntoView {
            #input
        }
    };

    TokenStream::from(expanded)
}

// app/routes/users/[id].rs
use iron_macros::route;
use leptos::*;

#[route]
pub async fn UserPage() -> impl IntoView {
    // Extract route params
    let params = use_params_map();
    let id = move || {
        params.with(|p| {
            p.get("id")
                .and_then(|s| s.parse::<i64>().ok())
        })
    };

    // Fetch user data
    let user_resource = create_resource(
        id,
        |id| async move {
            match id {
                Some(id) => get_user(id).await,
                None => Ok(None),
            }
        },
    );

    view! {
        <Suspense fallback=|| view! { <p>"Loading..."</p> }>
            {move || {
                user_resource.get().map(|result| {
                    match result {
                        Ok(Some(user)) => view! {
                            <div>
                                <h1>{user.username}</h1>
                                <p>{user.email}</p>
                            </div>
                        }.into_view(),
                        Ok(None) => view! {
                            <p>"User not found"</p>
                        }.into_view(),
                        Err(e) => view! {
                            <p class="error">{e.to_string()}</p>
                        }.into_view(),
                    }
                })
            }}
        </Suspense>
    }
}
```

### 3.2 Server Routes vs Client Routes

**Route Type Classification:**

```rust
// iron-core/src/router/types.rs

#[derive(Debug, Clone)]
pub enum RouteType {
    /// SSR route - rendered on server, hydrated on client
    Ssr {
        path: String,
        component: ComponentFn,
    },
    /// API route - server function endpoint only
    Api {
        path: String,
        handler: ServerFn,
    },
    /// Static route - pre-rendered at build time
    Static {
        path: String,
        component: ComponentFn,
        data_fn: Option<DataFn>,
    },
    /// Client-only route - rendered entirely on client
    Client {
        path: String,
        component: ComponentFn,
    },
}

// Route discovery from file system
pub fn discover_routes(routes_dir: &Path) -> Vec<RouteDefinition> {
    let mut routes = Vec::new();

    for entry in WalkDir::new(routes_dir) {
        let entry = entry?;
        let path = entry.path();

        if path.extension() == Some(OsStr::new("rs")) {
            let route = RouteDefinition::from_file(path)?;
            routes.push(route);
        }
    }

    routes
}
```

### 3.3 Dynamic Route Parameters

**Parameter Extraction:**

```rust
// iron-core/src/router/params.rs
use leptos::*;
use leptos_router::*;

/// Type-safe route parameters
pub trait RouteParams: Sized {
    fn from_params(params: &ParamsMap) -> Result<Self, ParamError>;
}

#[derive(Debug, Clone)]
pub enum ParamError {
    Missing(String),
    ParseError(String),
}

// Example: User ID parameter
#[derive(Debug, Clone)]
pub struct UserIdParam {
    pub id: i64,
}

impl RouteParams for UserIdParam {
    fn from_params(params: &ParamsMap) -> Result<Self, ParamError> {
        let id = params
            .get("id")
            .ok_or_else(|| ParamError::Missing("id".to_string()))?
            .parse()
            .map_err(|_| ParamError::ParseError("id must be a number".to_string()))?;

        Ok(Self { id })
    }
}

/// Hook for type-safe params
pub fn use_route_params<T: RouteParams>() -> Result<T, ParamError> {
    let params = use_params_map();
    params.with(|p| T::from_params(p))
}

// Usage in component
#[component]
pub fn UserPage() -> impl IntoView {
    let params = use_route_params::<UserIdParam>();

    view! {
        {move || {
            match params.as_ref() {
                Ok(p) => view! { <UserDetail id=p.id /> },
                Err(e) => view! { <ErrorPage error=e.clone() /> },
            }
        }}
    }
}
```

### 3.4 Nested Routing Patterns

**Nested Route Structure:**

```rust
// app/routes/dashboard/mod.rs
use leptos::*;
use leptos_router::*;

#[component]
pub fn DashboardLayout() -> impl IntoView {
    view! {
        <div class="dashboard">
            <DashboardSidebar />
            <main>
                <Outlet />  // Nested routes render here
            </main>
        </div>
    }
}

// Route definition
pub fn dashboard_routes() -> Vec<Route> {
    vec![
        Route::new("/dashboard")
            .component(DashboardLayout)
            .children(vec![
                Route::new("").component(DashboardHome),
                Route::new("analytics").component(Analytics),
                Route::new("settings").component(Settings),
            ])
    ]
}
```

### 3.5 Route Preloading and Code Splitting

**Lazy Loading Strategy:**

```rust
// iron-core/src/router/lazy.rs
use leptos::*;

/// Lazy-load route component
pub fn lazy_route<F, Fut>(
    loader: F,
) -> impl Fn() -> View
where
    F: Fn() -> Fut + 'static,
    Fut: Future<Output = View> + 'static,
{
    move || {
        let component = create_resource(
            || (),
            |_| loader(),
        );

        view! {
            <Suspense fallback=|| view! { <LoadingSpinner /> }>
                {move || component.get()}
            </Suspense>
        }
    }
}

// Usage
let user_route = lazy_route(|| async {
    // Dynamically import component
    load_user_component().await
});

/// Preload route on link hover
#[component]
pub fn PreloadLink(
    href: String,
    children: ChildrenFn,
) -> impl IntoView {
    let preload = create_action(|href: &String| {
        let href = href.clone();
        async move {
            preload_route(&href).await;
        }
    });

    view! {
        <a
            href=href.clone()
            on:mouseenter=move |_| preload.dispatch(href.clone())
        >
            {children()}
        </a>
    }
}
```

---

## 4. Component Architecture

### 4.1 Component File Structure

**Recommended Organization:**

```
app/src/
├─ components/
│  ├─ shared/           # Shared server + client components
│  │  ├─ button.rs
│  │  ├─ form.rs
│  │  └─ layout.rs
│  ├─ server/           # Server-only components
│  │  ├─ data_fetcher.rs
│  │  └─ auth_check.rs
│  ├─ client/           # Client-only components (islands)
│  │  ├─ interactive_chart.rs
│  │  ├─ real_time_updates.rs
│  │  └─ animations.rs
│  └─ mod.rs
├─ routes/              # File-based routes
├─ api/                 # Server functions
└─ lib.rs
```

### 4.2 Shared Components (Server + Client)

```rust
// app/src/components/shared/button.rs
use leptos::*;

#[component]
pub fn Button(
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] on_click: Option<Callback<MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let class = move || {
        format!(
            "btn btn-{}{}",
            variant.as_str(),
            if disabled { " btn-disabled" } else { "" }
        )
    };

    view! {
        <button
            class=class
            disabled=disabled
            on:click=move |ev| {
                if let Some(handler) = on_click {
                    handler.call(ev);
                }
            }
        >
            {children()}
        </button>
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Danger,
}

impl ButtonVariant {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Danger => "danger",
        }
    }
}
```

### 4.3 Server-Only Components

```rust
// app/src/components/server/data_fetcher.rs
use leptos::*;

/// Server-only component for data fetching
/// Runs only during SSR, not shipped to client
#[component]
pub fn ServerDataFetcher<F, Fut, T>(
    fetch_fn: F,
    children: ChildrenFnMut<T>,
) -> impl IntoView
where
    F: Fn() -> Fut + 'static,
    Fut: Future<Output = T> + 'static,
    T: Clone + 'static,
{
    cfg_if! {
        if #[cfg(feature = "ssr")] {
            // Server: fetch data synchronously during SSR
            let data = create_blocking_resource(|| (), |_| fetch_fn());

            view! {
                <Suspense fallback=|| view! { <p>"Loading..."</p> }>
                    {move || {
                        data.get().map(|d| children(d))
                    }}
                </Suspense>
            }
        } else {
            // Client: data already embedded in HTML
            // This component doesn't exist on client
            view! { }
        }
    }
}
```

### 4.4 Client-Only Components (Islands)

```rust
// app/src/components/client/interactive_chart.rs
use leptos::*;

/// Client-only interactive chart component
/// Only hydrated on client, not rendered on server
#[component]
pub fn InteractiveChart(
    data: Vec<DataPoint>,
) -> impl IntoView {
    cfg_if! {
        if #[cfg(feature = "hydrate")] {
            // Client: full interactivity
            let (selected, set_selected) = create_signal(None);

            view! {
                <div class="chart-container">
                    <canvas
                        ref=canvas_ref
                        on:click=move |ev| {
                            // Handle interactions
                            set_selected(Some(get_point_at(ev)));
                        }
                    />
                    {move || {
                        selected.get().map(|point| {
                            view! { <Tooltip data=point /> }
                        })
                    }}
                </div>
            }
        } else {
            // Server: static placeholder
            view! {
                <div
                    class="chart-container"
                    data-island="interactive-chart"
                    data-props=serde_json::to_string(&data).unwrap()
                >
                    <noscript>
                        "Interactive chart requires JavaScript"
                    </noscript>
                </div>
            }
        }
    }
}
```

### 4.5 Component Composition Patterns

**Higher-Order Components:**

```rust
// app/src/components/hoc/with_auth.rs
use leptos::*;

/// HOC for protected components
pub fn with_auth<F, V>(
    component: F,
) -> impl Fn() -> View
where
    F: Fn() -> V + 'static,
    V: IntoView + 'static,
{
    move || {
        let user = use_current_user();

        match user {
            Some(_) => component().into_view(),
            None => view! {
                <Redirect path="/login" />
            }.into_view(),
        }
    }
}

// Usage
#[component]
fn ProtectedPage() -> impl IntoView {
    with_auth(|| view! {
        <div>"Protected content"</div>
    })
}
```

**Render Props Pattern:**

```rust
#[component]
pub fn DataProvider<F, T>(
    fetch: F,
    children: ChildrenFnMut<Signal<Option<T>>>,
) -> impl IntoView
where
    F: Fn() -> Future<Output = Result<T, Error>> + 'static,
    T: Clone + 'static,
{
    let data = create_resource(|| (), |_| fetch());
    let signal = create_signal(None);

    create_effect(move |_| {
        if let Some(Ok(value)) = data.get() {
            signal.1.set(Some(value));
        }
    });

    view! {
        {children(signal.0)}
    }
}

// Usage
view! {
    <DataProvider fetch=fetch_users>
        {|users| view! {
            {move || {
                users.get().map(|u| view! { <UserList users=u /> })
            }}
        }}
    </DataProvider>
}
```

---

## 5. Performance Optimization

### 5.1 Streaming SSR

**Implementation:**

```rust
// iron-core/src/ssr/streaming.rs
use leptos::*;
use futures::stream::Stream;

/// Stream HTML as components resolve
pub async fn render_to_stream<F>(
    app_fn: F,
) -> impl Stream<Item = String>
where
    F: Fn() -> View + Clone + Send + 'static,
{
    leptos_axum::render_app_to_stream_with_context(
        move || {
            provide_db_pool(pool);
            provide_app_state(state);
        },
        app_fn,
        move || {},
    )
    .await
}

/// Stream with out-of-order streaming for Suspense boundaries
pub fn render_to_stream_out_of_order<F>(
    app_fn: F,
) -> impl Stream<Item = String>
where
    F: Fn() -> View + 'static,
{
    // Render shell immediately
    // Stream Suspense boundaries as they resolve
    leptos_axum::render_app_async_stream_with_context(
        || {},
        app_fn,
        || {},
    )
}
```

### 5.2 Selective Hydration

**Islands Architecture:**

```rust
// iron-core/src/ssr/islands.rs

/// Mark component as island (selective hydration)
#[component]
pub fn Island<F, V>(
    children: F,
    #[prop(optional)] name: Option<String>,
) -> impl IntoView
where
    F: Fn() -> V + 'static,
    V: IntoView,
{
    cfg_if! {
        if #[cfg(feature = "ssr")] {
            // Server: render with hydration boundary
            let island_id = name.unwrap_or_else(|| nanoid::nanoid!());

            view! {
                <div
                    data-island=island_id.clone()
                    data-hydrate="lazy"
                >
                    {children()}
                </div>
                <script type="application/json" data-island-props=island_id>
                    // Serialize props for hydration
                </script>
            }
        } else {
            // Client: normal rendering
            children()
        }
    }
}

// Client-side hydration manager
#[cfg(feature = "hydrate")]
pub fn hydrate_islands() {
    // Find all island markers
    let islands = document()
        .query_selector_all("[data-island]")
        .unwrap();

    for i in 0..islands.length() {
        let island = islands.get(i).unwrap();
        let strategy = island.get_attribute("data-hydrate");

        match strategy.as_deref() {
            Some("lazy") => hydrate_when_visible(island),
            Some("idle") => hydrate_when_idle(island),
            Some("interaction") => hydrate_on_interaction(island),
            _ => hydrate_immediately(island),
        }
    }
}
```

### 5.3 Code Splitting Strategies

**Route-Based Splitting:**

```rust
// Cargo.toml configuration
[profile.release]
lto = "thin"
opt-level = "z"
codegen-units = 1

# Enable dynamic linking for faster dev builds
[profile.dev]
split-debuginfo = "unpacked"

// Build configuration
use trunk::config::Build;

let build_config = Build {
    // Split by route
    public_url: "/".to_string(),
    // Chunk by route
    filehash: true,
    // Preload critical chunks
    preload: vec![
        "index".to_string(),
        "auth".to_string(),
    ],
    ..Default::default()
};
```

### 5.4 Asset Optimization

**Static Asset Handling:**

```rust
// iron-core/src/assets/mod.rs

/// Asset manifest for fingerprinted files
#[derive(Debug, Deserialize)]
pub struct AssetManifest {
    files: HashMap<String, AssetInfo>,
}

#[derive(Debug, Deserialize)]
pub struct AssetInfo {
    pub file: String,
    pub hash: String,
    pub size: u64,
}

/// Helper for referencing assets in templates
pub fn asset_url(path: &str) -> String {
    let manifest = ASSET_MANIFEST.get_or_init(load_manifest);

    manifest
        .files
        .get(path)
        .map(|info| format!("/assets/{}", info.file))
        .unwrap_or_else(|| format!("/assets/{}", path))
}

// Usage in components
view! {
    <link rel="stylesheet" href=asset_url("styles/main.css") />
    <script src=asset_url("js/app.js")></script>
}
```

### 5.5 Caching Strategies

**Server-Side Caching:**

```rust
// iron-core/src/cache/ssr.rs
use std::sync::Arc;
use moka::future::Cache;

/// SSR cache for rendered components
pub struct SsrCache {
    cache: Cache<String, Arc<String>>,
}

impl SsrCache {
    pub fn new(max_capacity: u64, ttl: Duration) -> Self {
        let cache = Cache::builder()
            .max_capacity(max_capacity)
            .time_to_live(ttl)
            .build();

        Self { cache }
    }

    /// Get or render component
    pub async fn get_or_render<F, Fut>(
        &self,
        key: String,
        render_fn: F,
    ) -> Arc<String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = String>,
    {
        self.cache
            .get_or_insert_with(key, async {
                Arc::new(render_fn().await)
            })
            .await
    }
}

/// Cache middleware for Axum
pub fn cache_layer() -> CacheLayer {
    CacheLayer::new(SsrCache::new(
        1000,  // max 1000 entries
        Duration::from_secs(300),  // 5 min TTL
    ))
}
```

**Client-Side Caching:**

```rust
// app/src/cache/client.rs

/// Client-side resource cache
pub fn use_cached_resource<T, F, Fut>(
    key: impl Into<String> + Clone,
    fetcher: F,
    ttl: Duration,
) -> Resource<String, Option<T>>
where
    F: Fn(String) -> Fut + 'static,
    Fut: Future<Output = Result<T, Error>> + 'static,
    T: Clone + Serialize + for<'de> Deserialize<'de> + 'static,
{
    create_resource(
        move || key.clone().into(),
        move |key| {
            let fetcher = fetcher.clone();
            async move {
                // Check localStorage cache first
                if let Some(cached) = get_from_cache::<T>(&key) {
                    if !is_expired(&key, ttl) {
                        return Ok(cached);
                    }
                }

                // Fetch fresh data
                let data = fetcher(key.clone()).await?;

                // Cache result
                save_to_cache(&key, &data);

                Ok(data)
            }
        },
    )
}
```

---

## 6. Build System

### 6.1 Cargo Build Integration

**Build Configuration:**

```toml
# Cargo.toml
[package]
name = "my-iron-app"
version = "0.1.0"
edition = "2021"

[dependencies]
iron-core = { path = "../iron-core" }
leptos = { version = "0.6", features = ["ssr"] }
leptos_axum = "0.6"
leptos_router = "0.6"

[features]
default = ["ssr"]
ssr = [
    "leptos/ssr",
    "leptos_axum/default",
]
hydrate = [
    "leptos/hydrate",
    "leptos_router/hydrate",
]

# Server binary
[[bin]]
name = "server"
path = "src/main.rs"
required-features = ["ssr"]

# WASM binary for client
[lib]
crate-type = ["cdylib"]
path = "src/lib.rs"

[profile.wasm-release]
inherits = "release"
opt-level = "z"
lto = true
codegen-units = 1
```

### 6.2 WASM Compilation

**Build Script:**

```bash
#!/bin/bash
# scripts/build-wasm.sh

set -e

echo "Building WASM client bundle..."

# Build WASM with optimizations
cargo build \
    --lib \
    --target wasm32-unknown-unknown \
    --profile wasm-release \
    --no-default-features \
    --features hydrate

# Optimize WASM binary
wasm-opt \
    target/wasm32-unknown-unknown/wasm-release/my_iron_app.wasm \
    -o public/pkg/app.wasm \
    -Oz

# Generate JS bindings
wasm-bindgen \
    target/wasm32-unknown-unknown/wasm-release/my_iron_app.wasm \
    --out-dir public/pkg \
    --target web \
    --no-typescript

echo "WASM build complete"
```

### 6.3 Asset Bundling

**Asset Pipeline:**

```rust
// build.rs
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=styles/");
    println!("cargo:rerun-if-changed=public/");

    // Compile Tailwind CSS
    Command::new("npx")
        .args(&[
            "tailwindcss",
            "-i", "styles/input.css",
            "-o", "public/output.css",
            "--minify",
        ])
        .status()
        .expect("Failed to compile Tailwind CSS");

    // Copy static assets
    copy_dir_all("public", "dist/public")
        .expect("Failed to copy static assets");
}

fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}
```

### 6.4 Development vs Production Builds

**Configuration:**

```rust
// iron-core/src/config/build.rs

#[derive(Debug, Clone)]
pub enum BuildMode {
    Development,
    Production,
}

impl BuildMode {
    pub fn from_env() -> Self {
        match std::env::var("IRON_ENV").as_deref() {
            Ok("production") | Ok("prod") => Self::Production,
            _ => Self::Development,
        }
    }

    pub fn is_dev(&self) -> bool {
        matches!(self, Self::Development)
    }

    pub fn is_prod(&self) -> bool {
        matches!(self, Self::Production)
    }
}

pub struct BuildConfig {
    pub mode: BuildMode,
    pub minify: bool,
    pub sourcemaps: bool,
    pub hot_reload: bool,
    pub asset_prefix: String,
}

impl BuildConfig {
    pub fn development() -> Self {
        Self {
            mode: BuildMode::Development,
            minify: false,
            sourcemaps: true,
            hot_reload: true,
            asset_prefix: "/".to_string(),
        }
    }

    pub fn production() -> Self {
        Self {
            mode: BuildMode::Production,
            minify: true,
            sourcemaps: false,
            hot_reload: false,
            asset_prefix: std::env::var("CDN_URL")
                .unwrap_or_else(|_| "/".to_string()),
        }
    }
}
```

### 6.5 Hot Reload Support

**Live Reload Server:**

```rust
// iron-cli/src/dev.rs
use notify::{Watcher, RecursiveMode, Event};
use tokio_tungstenite::tungstenite::Message;

pub async fn start_dev_server(config: DevConfig) -> Result<()> {
    // Start file watcher
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx)?;

    watcher.watch(
        Path::new("app/src"),
        RecursiveMode::Recursive,
    )?;

    // WebSocket server for live reload
    let ws_server = tokio::spawn(async move {
        let listener = TcpListener::bind("127.0.0.1:3001").await?;

        while let Ok((stream, _)) = listener.accept().await {
            let ws_stream = tokio_tungstenite::accept_async(stream).await?;

            // Send reload message on file change
            tokio::spawn(handle_ws_client(ws_stream, rx.clone()));
        }

        Ok::<_, Error>(())
    });

    // Start app server
    let app_server = tokio::spawn(async move {
        run_app_server(config).await
    });

    tokio::try_join!(ws_server, app_server)?;

    Ok(())
}

async fn handle_ws_client(
    ws: WebSocketStream,
    mut rx: Receiver<Event>,
) -> Result<()> {
    while let Ok(event) = rx.recv() {
        if matches!(event.kind, EventKind::Modify(_)) {
            ws.send(Message::Text("reload".to_string())).await?;
        }
    }

    Ok(())
}
```

**Client Reload Script:**

```rust
// Client-side hot reload
#[cfg(debug_assertions)]
pub fn init_hot_reload() {
    use wasm_bindgen::prelude::*;

    let ws = web_sys::WebSocket::new("ws://localhost:3001")
        .expect("Failed to create WebSocket");

    let onmessage = Closure::wrap(Box::new(move |_| {
        web_sys::window()
            .unwrap()
            .location()
            .reload()
            .unwrap();
    }) as Box<dyn FnMut(JsValue)>);

    ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
    onmessage.forget();
}
```

---

## 7. Implementation Roadmap

### Phase 4.1: Core SSR Infrastructure (Week 1-2)

**Deliverables:**
1. Basic Leptos-Axum integration
2. SSR rendering pipeline
3. Client hydration setup
4. Development server with hot reload

**Files to Create:**
```
iron-core/src/
├─ ssr/
│  ├─ mod.rs              # Public API
│  ├─ render.rs           # SSR rendering
│  ├─ hydration.rs        # Hydration logic
│  ├─ context.rs          # SSR context provider
│  └─ error.rs            # Error types
├─ assets/
│  ├─ mod.rs              # Asset handling
│  └─ manifest.rs         # Asset manifest
└─ lib.rs                 # Export new modules
```

**Implementation Steps:**

```rust
// Step 1: Basic SSR handler
// iron-core/src/ssr/mod.rs

use leptos::*;
use leptos_axum::{generate_route_list, LeptosRoutes};
use axum::{Router, Extension};

pub fn create_ssr_handler<F>(
    leptos_options: LeptosOptions,
    app_fn: F,
    db_pool: PgPool,
) -> Router
where
    F: Fn() -> View + Clone + Send + 'static,
{
    let routes = generate_route_list(app_fn.clone());

    Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            {
                let pool = db_pool.clone();
                move || provide_context(pool.clone())
            },
            app_fn,
        )
        .layer(Extension(leptos_options))
        .layer(Extension(db_pool))
}

// Step 2: Integrate with existing server
// iron-core/src/server.rs (modify existing)

impl IronServer {
    pub fn with_ssr<F>(
        mut self,
        app_fn: F,
        db_pool: PgPool,
    ) -> Self
    where
        F: Fn() -> View + Clone + Send + 'static,
    {
        let leptos_options = LeptosOptions::builder()
            .output_name("iron-app")
            .site_root("public")
            .site_pkg_dir("pkg")
            .env(if cfg!(debug_assertions) {
                leptos_config::Env::DEV
            } else {
                leptos_config::Env::PROD
            })
            .build();

        let ssr_router = create_ssr_handler(
            leptos_options,
            app_fn,
            db_pool,
        );

        self.router = self.router.merge(ssr_router);
        self
    }
}
```

### Phase 4.2: Server Functions (Week 3)

**Deliverables:**
1. Server function infrastructure
2. Database integration helpers
3. Error handling system
4. Authentication helpers

**Implementation:**

```rust
// iron-core/src/ssr/server_fn.rs

/// Helper macro for server functions with DB access
#[macro_export]
macro_rules! server_fn_with_db {
    ($name:ident, $input:ty => $output:ty, $body:expr) => {
        #[server($name, "/api")]
        pub async fn $name(input: $input) -> Result<$output, ServerFnError> {
            let pool = use_context::<PgPool>()
                .ok_or_else(|| ServerFnError::ServerError(
                    "Database pool not available".to_string()
                ))?;

            $body(pool, input).await
                .map_err(|e| ServerFnError::ServerError(e.to_string()))
        }
    };
}

// Usage example
server_fn_with_db!(
    GetUsers,
    () => Vec<User>,
    |pool, _| async move {
        sqlx::query_as!(User, "SELECT * FROM users")
            .fetch_all(&pool)
            .await
    }
);
```

### Phase 4.3: Routing Integration (Week 4)

**Deliverables:**
1. File-based route discovery
2. Route parameter extraction
3. Nested routing support
4. Route preloading

**Implementation:**

```rust
// iron-macros/src/route_discovery.rs

/// Discover routes from file system at compile time
pub fn discover_routes_macro(input: TokenStream) -> TokenStream {
    let routes_dir = parse_macro_input!(input as LitStr);
    let routes_path = Path::new(&routes_dir.value());

    let mut route_definitions = Vec::new();

    for entry in WalkDir::new(routes_path) {
        let entry = entry.unwrap();
        if entry.file_type().is_file() {
            if let Some(route) = parse_route_file(entry.path()) {
                route_definitions.push(route);
            }
        }
    }

    // Generate route registration code
    let routes = route_definitions.iter().map(|route| {
        let path = &route.path;
        let component = &route.component;

        quote! {
            <Route path=#path view=#component />
        }
    });

    quote! {
        <Routes>
            #(#routes)*
        </Routes>
    }.into()
}
```

### Phase 4.4: Component System (Week 5)

**Deliverables:**
1. Component library structure
2. Server/client component separation
3. Islands architecture
4. Component composition patterns

**Starter Components:**

```rust
// app/src/components/shared/mod.rs

mod button;
mod form;
mod layout;
mod navigation;
mod card;

pub use button::Button;
pub use form::{Form, Input, Select};
pub use layout::{Layout, Container, Grid};
pub use navigation::{Nav, NavLink};
pub use card::Card;
```

### Phase 4.5: Performance & Build (Week 6)

**Deliverables:**
1. Streaming SSR
2. Code splitting
3. Asset optimization
4. Caching layer

**Build Scripts:**

```bash
# scripts/build.sh
#!/bin/bash

set -e

echo "Building Iron application..."

# Build server
echo "1. Building server binary..."
cargo build --bin server --release --features ssr

# Build client WASM
echo "2. Building WASM client..."
./scripts/build-wasm.sh

# Optimize assets
echo "3. Optimizing assets..."
npm run build:css
npm run build:js

# Generate asset manifest
echo "4. Generating asset manifest..."
cargo run --bin generate-manifest

echo "Build complete! Output in dist/"
```

### Integration Checklist

**Phase 4 Integration Points:**

- [ ] Leptos SSR handler integrated with Axum server
- [ ] Database pool accessible in server functions
- [ ] File-based routing generates Leptos routes
- [ ] SSR rendering with database queries
- [ ] Client hydration with serialized state
- [ ] Server functions for API endpoints
- [ ] Authentication middleware integration
- [ ] Error boundary components
- [ ] Streaming SSR for Suspense boundaries
- [ ] Code splitting by route
- [ ] Asset fingerprinting and manifest
- [ ] Hot reload in development
- [ ] Production build optimization

### Example Application Structure

```
my-iron-app/
├─ app/
│  ├─ src/
│  │  ├─ components/      # Reusable components
│  │  ├─ routes/          # File-based routes
│  │  ├─ api/             # Server functions
│  │  ├─ lib.rs           # Client entry point
│  │  └─ main.rs          # Server entry point
│  ├─ styles/             # CSS/Tailwind
│  └─ public/             # Static assets
├─ migrations/            # Database migrations
├─ Cargo.toml
├─ package.json          # For CSS/JS tooling
└─ iron.toml             # Iron configuration
```

### Migration Guide for Developers

**From Pure Axum to Iron + Leptos:**

```rust
// Before: Pure Axum handler
async fn user_handler(
    Path(id): Path<i64>,
    State(pool): State<PgPool>,
) -> Result<Json<User>, StatusCode> {
    let user = sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(user))
}

// After: Iron + Leptos
#[server(GetUser, "/api")]
async fn get_user(id: i64) -> Result<User, ServerFnError> {
    let pool = use_db_pool()?;

    sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
        .fetch_one(&pool)
        .await
        .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

#[component]
fn UserPage() -> impl IntoView {
    let params = use_params::<UserIdParam>();
    let user = create_resource(
        move || params.get().ok().map(|p| p.id),
        |id| async move {
            match id {
                Some(id) => get_user(id).await.ok(),
                None => None,
            }
        },
    );

    view! {
        <Suspense fallback=|| view! { <p>"Loading..."</p> }>
            {move || user.get().map(|u| {
                match u {
                    Some(user) => view! { <UserDetail user=user /> },
                    None => view! { <p>"User not found"</p> },
                }
            })}
        </Suspense>
    }
}
```

---

## Summary

This architecture provides:

✅ **Type-Safe SSR** - Full type safety from server to client
✅ **Zero-Cost Abstractions** - Compile-time optimizations throughout
✅ **Next.js-like DX** - File-based routing, server functions, automatic code splitting
✅ **Database Integration** - Seamless SQLx integration via context
✅ **Performance** - Streaming SSR, selective hydration, code splitting
✅ **Production-Ready** - Caching, error handling, authentication patterns
✅ **Scalable** - Islands architecture, lazy loading, optimized builds

### Next Steps

1. Implement Phase 4.1 (Core SSR Infrastructure)
2. Create example application demonstrating patterns
3. Write integration tests for SSR → hydration flow
4. Document component library conventions
5. Benchmark SSR performance vs competitors

### Questions to Resolve

1. **Static Site Generation (SSG)**: Should we support pre-rendering routes at build time?
2. **Internationalization (i18n)**: Built-in support or leave to user space?
3. **Real-time Features**: WebSocket integration strategy with Leptos?
4. **Testing Strategy**: Integration testing approach for SSR components?
5. **Deployment**: Docker/containerization recommendations?

---

**Document Version**: 1.0
**Last Updated**: 2025-11-21
**Status**: Architecture Design Complete - Ready for Implementation
