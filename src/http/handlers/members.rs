use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Member;

#[laravel::input(fills = Member)]
#[validate(anyone)]
pub struct StoreMember {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255), unique(Member::email))]
    pub email: String,
}

pub async fn index() -> laravel::Result<Page> {
    let members = Member::query().order_by(Member::name.asc()).get().await?;

    Ok(inertia::render("Members/Index", props! { members }))
}

pub async fn store(Valid(input): Valid<StoreMember>) -> laravel::Result<Redirect> {
    create!(Member { ..input }).await?;

    Ok(redirect!(index))
}
