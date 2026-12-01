use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{registered_users, sessions, tasks, welcome};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registered_users::create);
        route.post("/register", registered_users::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", welcome::show);
        route.get("/tasks", tasks::index);
        route.post("/tasks", tasks::store);
        route.patch("/tasks/{task}", tasks::update);
        route.delete("/tasks/{task}", tasks::destroy);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
