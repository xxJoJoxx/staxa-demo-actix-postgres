use actix_web::{web, HttpResponse};
use serde::Deserialize;
use sqlx::PgPool;
use tera::Tera;

use crate::db;
use crate::models::ContactForm;

#[derive(Debug, Deserialize)]
pub struct FlashQuery {
    pub msg: Option<String>,
}

fn flash_message(msg: &str) -> (&str, &str) {
    match msg {
        "created" => ("success", "Contact created successfully."),
        "updated" => ("success", "Contact updated successfully."),
        "deleted" => ("success", "Contact deleted successfully."),
        _ => ("info", msg),
    }
}

fn validate_form(form: &ContactForm) -> Vec<String> {
    let mut errors = Vec::new();
    if form.name.trim().is_empty() {
        errors.push("Name is required.".to_string());
    }
    if form.email.trim().is_empty() {
        errors.push("Email is required.".to_string());
    } else if !form.email.contains('@') || !form.email.contains('.') {
        errors.push("Email must be a valid format.".to_string());
    }
    errors
}

// --- HTML Handlers ---

pub async fn index(
    tmpl: web::Data<Tera>,
    pool: web::Data<PgPool>,
    query: web::Query<FlashQuery>,
) -> HttpResponse {
    let contacts = db::list_contacts(pool.get_ref()).await.unwrap_or_default();
    let mut ctx = tera::Context::new();
    ctx.insert("contacts", &contacts);
    if let Some(ref msg) = query.msg {
        let (flash_type, flash_text) = flash_message(msg);
        ctx.insert("flash_type", flash_type);
        ctx.insert("flash_message", flash_text);
    }
    let body = tmpl.render("index.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(body)
}

pub async fn new_form(tmpl: web::Data<Tera>) -> HttpResponse {
    let mut ctx = tera::Context::new();
    ctx.insert("editing", &false);
    ctx.insert("errors", &Vec::<String>::new());
    ctx.insert("form_name", &"");
    ctx.insert("form_email", &"");
    ctx.insert("form_phone", &"");
    ctx.insert("form_notes", &"");
    let body = tmpl.render("form.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(body)
}

pub async fn create(
    tmpl: web::Data<Tera>,
    pool: web::Data<PgPool>,
    form: web::Form<ContactForm>,
) -> HttpResponse {
    let errors = validate_form(&form);
    if !errors.is_empty() {
        let mut ctx = tera::Context::new();
        ctx.insert("editing", &false);
        ctx.insert("errors", &errors);
        ctx.insert("form_name", &form.name);
        ctx.insert("form_email", &form.email);
        ctx.insert("form_phone", &form.phone.as_deref().unwrap_or(""));
        ctx.insert("form_notes", &form.notes.as_deref().unwrap_or(""));
        let body = tmpl.render("form.html", &ctx).unwrap();
        return HttpResponse::BadRequest()
            .content_type("text/html")
            .body(body);
    }

    match db::create_contact(pool.get_ref(), &form).await {
        Ok(_) => HttpResponse::SeeOther()
            .insert_header(("Location", "/?msg=created"))
            .finish(),
        Err(_) => HttpResponse::InternalServerError().body("Failed to create contact"),
    }
}

pub async fn show(
    tmpl: web::Data<Tera>,
    pool: web::Data<PgPool>,
    path: web::Path<i32>,
    query: web::Query<FlashQuery>,
) -> HttpResponse {
    let id = path.into_inner();
    match db::get_contact(pool.get_ref(), id).await {
        Ok(Some(contact)) => {
            let mut ctx = tera::Context::new();
            ctx.insert("contact", &contact);
            if let Some(ref msg) = query.msg {
                let (flash_type, flash_text) = flash_message(msg);
                ctx.insert("flash_type", flash_type);
                ctx.insert("flash_message", flash_text);
            }
            let body = tmpl.render("show.html", &ctx).unwrap();
            HttpResponse::Ok().content_type("text/html").body(body)
        }
        _ => HttpResponse::NotFound().body("Contact not found"),
    }
}

pub async fn edit_form(
    tmpl: web::Data<Tera>,
    pool: web::Data<PgPool>,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    match db::get_contact(pool.get_ref(), id).await {
        Ok(Some(contact)) => {
            let mut ctx = tera::Context::new();
            ctx.insert("editing", &true);
            ctx.insert("contact_id", &contact.id);
            ctx.insert("errors", &Vec::<String>::new());
            ctx.insert("form_name", &contact.name);
            ctx.insert("form_email", &contact.email);
            ctx.insert("form_phone", &contact.phone.as_deref().unwrap_or(""));
            ctx.insert("form_notes", &contact.notes.as_deref().unwrap_or(""));
            let body = tmpl.render("form.html", &ctx).unwrap();
            HttpResponse::Ok().content_type("text/html").body(body)
        }
        _ => HttpResponse::NotFound().body("Contact not found"),
    }
}

pub async fn update(
    tmpl: web::Data<Tera>,
    pool: web::Data<PgPool>,
    path: web::Path<i32>,
    form: web::Form<ContactForm>,
) -> HttpResponse {
    let id = path.into_inner();
    let errors = validate_form(&form);
    if !errors.is_empty() {
        let mut ctx = tera::Context::new();
        ctx.insert("editing", &true);
        ctx.insert("contact_id", &id);
        ctx.insert("errors", &errors);
        ctx.insert("form_name", &form.name);
        ctx.insert("form_email", &form.email);
        ctx.insert("form_phone", &form.phone.as_deref().unwrap_or(""));
        ctx.insert("form_notes", &form.notes.as_deref().unwrap_or(""));
        let body = tmpl.render("form.html", &ctx).unwrap();
        return HttpResponse::BadRequest()
            .content_type("text/html")
            .body(body);
    }

    match db::update_contact(pool.get_ref(), id, &form).await {
        Ok(Some(_)) => HttpResponse::SeeOther()
            .insert_header(("Location", format!("/contacts/{}?msg=updated", id)))
            .finish(),
        _ => HttpResponse::NotFound().body("Contact not found"),
    }
}

pub async fn delete(pool: web::Data<PgPool>, path: web::Path<i32>) -> HttpResponse {
    let id = path.into_inner();
    match db::delete_contact(pool.get_ref(), id).await {
        Ok(true) => HttpResponse::SeeOther()
            .insert_header(("Location", "/?msg=deleted"))
            .finish(),
        _ => HttpResponse::NotFound().body("Contact not found"),
    }
}

// --- API Handlers ---

pub async fn api_list(pool: web::Data<PgPool>) -> HttpResponse {
    match db::list_contacts(pool.get_ref()).await {
        Ok(contacts) => HttpResponse::Ok().json(contacts),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}

pub async fn api_get(pool: web::Data<PgPool>, path: web::Path<i32>) -> HttpResponse {
    let id = path.into_inner();
    match db::get_contact(pool.get_ref(), id).await {
        Ok(Some(contact)) => HttpResponse::Ok().json(contact),
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({"error": "not found"})),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}

pub async fn api_create(
    pool: web::Data<PgPool>,
    body: web::Json<ContactForm>,
) -> HttpResponse {
    let errors = validate_form(&body);
    if !errors.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({"errors": errors}));
    }
    match db::create_contact(pool.get_ref(), &body).await {
        Ok(contact) => HttpResponse::Created().json(contact),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}

pub async fn api_update(
    pool: web::Data<PgPool>,
    path: web::Path<i32>,
    body: web::Json<ContactForm>,
) -> HttpResponse {
    let id = path.into_inner();
    let errors = validate_form(&body);
    if !errors.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({"errors": errors}));
    }
    match db::update_contact(pool.get_ref(), id, &body).await {
        Ok(Some(contact)) => HttpResponse::Ok().json(contact),
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({"error": "not found"})),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}

pub async fn api_delete(pool: web::Data<PgPool>, path: web::Path<i32>) -> HttpResponse {
    let id = path.into_inner();
    match db::delete_contact(pool.get_ref(), id).await {
        Ok(true) => HttpResponse::NoContent().finish(),
        Ok(false) => HttpResponse::NotFound().json(serde_json::json!({"error": "not found"})),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}

// --- Health Check ---

pub async fn healthz(pool: web::Data<PgPool>) -> HttpResponse {
    match db::check_health(pool.get_ref()).await {
        Ok(()) => HttpResponse::Ok().json(serde_json::json!({"status": "ok"})),
        Err(_) => HttpResponse::ServiceUnavailable()
            .json(serde_json::json!({"status": "error", "detail": "database unreachable"})),
    }
}
