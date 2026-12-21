use laravel::inertia::{self, props, Page};
use laravel::prelude::{Redirect, Request};
use laravel::{OrAbort, Result};
use laravel::model::{create, update};
use crate::models::User;

#[laravel::input]
struct UserInput {
    name: Option<String>,
    email: Option<String>,
    password: Option<String>
}

pub async fn index() -> Result<Page> {
    let users = User::all().await?;
    Ok(inertia::render("Users/Index", props! { users => users }))
}

pub async fn create() -> Page {
    inertia::render("Users/Create", props! {})
}

pub async fn store(request: Request) -> Result<Redirect> {
    let input = request.parse::<UserInput>()?;
    let name = input.name.or_abort(422)?;
    let email = input.email.or_abort(422)?;
    let password = input.password.or_abort(422)?;

    create!(User {
        name,
        email,
        password,
    })
        .await?;

    Ok(Redirect::to("/users"))
}

pub async fn show(user: User) -> Page {
    inertia::render("Users/Show", props! { user => user })
}

pub async fn edit(user: User) -> Page {
    inertia::render("Users/Edit", props! { user => user })
}

pub async fn update(mut user: User, request: Request) -> Result<Redirect> {
    let input = request.parse::<UserInput>()?;
    let name = input.name.or_abort(422)?;
    let email = input.email.or_abort(422)?;

    update!(user {
        name,
        email,
    })
        .await?;

    Ok(Redirect::back())
}

pub async fn destroy(user: User) -> Result<Redirect> {
    user.delete().await?;
    
    Ok(Redirect::to("/users"))
}