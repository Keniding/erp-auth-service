use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Photo;

#[laravel::input(fills = Photo)]
#[validate(anyone)]
pub struct PhotoInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(255))]
    url: String,
}

pub async fn index() -> laravel::Result<Page> {
    let photos = Photo::all().await?;

    Ok(inertia::render("Photos/Index", props! { photos => photos }))
}

pub async fn create() -> Page {
    inertia::render("Photos/Create", props! {})
}

pub async fn store(Valid(input): Valid<PhotoInput>) -> laravel::Result<Redirect> {
    create!(Photo { ..input }).await?;

    Ok(Redirect::to("/photos"))
}

pub async fn show(photo: Photo) -> Page {
    inertia::render("Photos/Show", props! { photo => photo })
}

pub async fn edit(photo: Photo) -> Page {
    inertia::render("Photos/Edit", props! { photo => photo })
}

pub async fn update(mut photo: Photo, Valid(input): Valid<PhotoInput>) -> laravel::Result<Redirect> {
    update!(photo { ..input }).await?;

    Ok(Redirect::to("/photos"))
}

pub async fn destroy(photo: Photo) -> laravel::Result<Redirect> {
    photo.delete().await?;

    Ok(Redirect::to("/photos"))
}
