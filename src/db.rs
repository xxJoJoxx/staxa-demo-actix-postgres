use sqlx::PgPool;

use crate::models::{Contact, ContactForm};

pub async fn list_contacts(pool: &PgPool) -> Result<Vec<Contact>, sqlx::Error> {
    sqlx::query_as::<_, Contact>("SELECT * FROM contacts ORDER BY id ASC")
        .fetch_all(pool)
        .await
}

pub async fn get_contact(pool: &PgPool, id: i32) -> Result<Option<Contact>, sqlx::Error> {
    sqlx::query_as::<_, Contact>("SELECT * FROM contacts WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn create_contact(pool: &PgPool, form: &ContactForm) -> Result<Contact, sqlx::Error> {
    sqlx::query_as::<_, Contact>(
        "INSERT INTO contacts (name, email, phone, notes) VALUES ($1, $2, $3, $4) RETURNING *",
    )
    .bind(&form.name)
    .bind(&form.email)
    .bind(&form.phone)
    .bind(&form.notes)
    .fetch_one(pool)
    .await
}

pub async fn update_contact(
    pool: &PgPool,
    id: i32,
    form: &ContactForm,
) -> Result<Option<Contact>, sqlx::Error> {
    sqlx::query_as::<_, Contact>(
        "UPDATE contacts SET name = $1, email = $2, phone = $3, notes = $4, updated_at = NOW() WHERE id = $5 RETURNING *",
    )
    .bind(&form.name)
    .bind(&form.email)
    .bind(&form.phone)
    .bind(&form.notes)
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn delete_contact(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM contacts WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn check_health(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").execute(pool).await?;
    Ok(())
}

pub async fn seed_contacts(pool: &PgPool) -> Result<(), sqlx::Error> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM contacts")
        .fetch_one(pool)
        .await?;

    if count.0 > 0 {
        return Ok(());
    }

    let seeds = vec![
        ContactForm {
            name: "Alice Johnson".to_string(),
            email: "alice@example.com".to_string(),
            phone: Some("555-0101".to_string()),
            notes: Some("Met at the Rust meetup".to_string()),
        },
        ContactForm {
            name: "Bob Smith".to_string(),
            email: "bob@example.com".to_string(),
            phone: Some("555-0102".to_string()),
            notes: Some("College friend".to_string()),
        },
        ContactForm {
            name: "Carol Williams".to_string(),
            email: "carol@example.com".to_string(),
            phone: Some("555-0103".to_string()),
            notes: None,
        },
    ];

    for seed in &seeds {
        create_contact(pool, seed).await?;
    }

    println!("Seeded 3 sample contacts");
    Ok(())
}
