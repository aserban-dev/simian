//! Owner of the `addresses` table (story 5-3, FR-33, NFR-S4, C-B4). Every query has
//! `user_id = $caller`; another user's id behaves exactly like an unknown one. Every
//! write runs in one transaction that first locks the caller's `users` row, so the
//! "exactly one default while any address exists" rule holds under concurrent calls.
//! Every call has its own timeout (C-8).

use std::time::Duration;

use simian_domain::address::{GeoPoint, GeocodeQuery, NewAddress};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{StoreError, bounded};

/// One stored address.
#[derive(Debug, Clone, PartialEq)]
pub struct Address {
    pub id: Uuid,
    pub name: String,
    pub street: String,
    pub city: String,
    pub postcode: String,
    pub country: String,
    pub is_default: bool,
    pub location: GeoPoint,
}

impl Address {
    /// The stored address text, for merging a patch.
    pub fn query(&self) -> GeocodeQuery {
        GeocodeQuery {
            street: self.street.clone(),
            city: self.city.clone(),
            postcode: self.postcode.clone(),
            country: self.country.clone(),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn address(
    id: Uuid,
    name: String,
    street: String,
    city: String,
    postcode: String,
    country: String,
    is_default: bool,
    lat: f64,
    lng: f64,
) -> Result<Address, StoreError> {
    Ok(Address {
        id,
        name,
        street,
        city,
        postcode,
        country,
        is_default,
        // The table CHECKs keep these in range; anything else is a broken store.
        location: GeoPoint::new(lat, lng).ok_or(StoreError::Unavailable)?,
    })
}

/// The new text and its location; they are always written together.
pub struct Relocation<'a> {
    pub text: &'a GeocodeQuery,
    pub location: GeoPoint,
}

/// The caller's addresses, oldest first.
pub async fn list(pool: &PgPool, t: Duration, user_id: Uuid) -> Result<Vec<Address>, StoreError> {
    let rows = bounded(
        t,
        sqlx::query!(
            "SELECT id, name, street, city, postcode, country, is_default, lat, lng FROM addresses WHERE user_id = $1 ORDER BY created_at, id",
            user_id
        )
        .fetch_all(pool),
    )
    .await?;
    rows.into_iter()
        .map(|r| {
            address(
                r.id,
                r.name,
                r.street,
                r.city,
                r.postcode,
                r.country,
                r.is_default,
                r.lat,
                r.lng,
            )
        })
        .collect()
}

/// One of the caller's addresses; `None` when it is unknown or someone else's.
pub async fn get(
    pool: &PgPool,
    t: Duration,
    user_id: Uuid,
    id: Uuid,
) -> Result<Option<Address>, StoreError> {
    let row = bounded(
        t,
        sqlx::query!(
            "SELECT id, name, street, city, postcode, country, is_default, lat, lng FROM addresses WHERE id = $1 AND user_id = $2",
            id,
            user_id
        )
        .fetch_optional(pool),
    )
    .await?;
    row.map(|r| {
        address(
            r.id,
            r.name,
            r.street,
            r.city,
            r.postcode,
            r.country,
            r.is_default,
            r.lat,
            r.lng,
        )
    })
    .transpose()
}

/// Starts a transaction holding the caller's `users` row lock. `None` when the user
/// row is gone.
async fn begin_locked(
    pool: &PgPool,
    t: Duration,
    user_id: Uuid,
) -> Result<Option<Transaction<'static, Postgres>>, StoreError> {
    let mut tx = bounded(t, pool.begin()).await?;
    let locked = bounded(
        t,
        sqlx::query_scalar!("SELECT id FROM users WHERE id = $1 FOR UPDATE", user_id)
            .fetch_optional(&mut *tx),
    )
    .await?;
    Ok(locked.map(|_| tx))
}

/// Clears the caller's current default, if any.
async fn clear_default(
    tx: &mut Transaction<'static, Postgres>,
    t: Duration,
    user_id: Uuid,
) -> Result<(), StoreError> {
    bounded(
        t,
        sqlx::query!(
            "UPDATE addresses SET is_default = false WHERE user_id = $1 AND is_default",
            user_id
        )
        .execute(&mut **tx),
    )
    .await?;
    Ok(())
}

/// Makes the caller's oldest address, other than `except`, the default. Returns
/// whether one existed.
async fn promote_oldest(
    tx: &mut Transaction<'static, Postgres>,
    t: Duration,
    user_id: Uuid,
    except: Uuid,
) -> Result<bool, StoreError> {
    let done = bounded(
        t,
        sqlx::query!(
            "UPDATE addresses SET is_default = true WHERE id = (SELECT id FROM addresses WHERE user_id = $1 AND id <> $2 ORDER BY created_at, id LIMIT 1) AND user_id = $1",
            user_id,
            except
        )
        .execute(&mut **tx),
    )
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Saves a new address with its location. It becomes the default when asked, or when
/// the caller has no default yet (their first address). `None` when the user row is gone.
pub async fn create(
    pool: &PgPool,
    t: Duration,
    user_id: Uuid,
    new: &NewAddress,
    location: GeoPoint,
) -> Result<Option<Address>, StoreError> {
    let Some(mut tx) = begin_locked(pool, t, user_id).await? else {
        return Ok(None);
    };
    let has_default = bounded(
        t,
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM addresses WHERE user_id = $1 AND is_default) AS "exists!""#,
            user_id
        )
        .fetch_one(&mut *tx),
    )
    .await?;
    let is_default = new.is_default || !has_default;
    if is_default {
        clear_default(&mut tx, t, user_id).await?;
    }
    let q = &new.query;
    let r = bounded(
        t,
        sqlx::query!(
            "INSERT INTO addresses (id, user_id, name, street, city, postcode, country, is_default, lat, lng) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id, name, street, city, postcode, country, is_default, lat, lng",
            Uuid::now_v7(),
            user_id,
            new.name,
            q.street,
            q.city,
            q.postcode,
            q.country,
            is_default,
            location.lat(),
            location.lng()
        )
        .fetch_one(&mut *tx),
    )
    .await?;
    bounded(t, tx.commit()).await?;
    address(
        r.id,
        r.name,
        r.street,
        r.city,
        r.postcode,
        r.country,
        r.is_default,
        r.lat,
        r.lng,
    )
    .map(Some)
}

/// Changes one of the caller's addresses in one UPDATE: `name`, the text and location
/// together, and the default flag. `is_default: Some(true)` moves the default here;
/// `Some(false)` on the default hands it to the oldest other address, or keeps it when
/// there is none. `None` when the address is unknown or someone else's.
pub async fn update(
    pool: &PgPool,
    t: Duration,
    user_id: Uuid,
    id: Uuid,
    name: Option<&str>,
    relocation: Option<Relocation<'_>>,
    is_default: Option<bool>,
) -> Result<Option<Address>, StoreError> {
    let Some(mut tx) = begin_locked(pool, t, user_id).await? else {
        return Ok(None);
    };
    let current = bounded(
        t,
        sqlx::query_scalar!(
            "SELECT is_default FROM addresses WHERE id = $1 AND user_id = $2",
            id,
            user_id
        )
        .fetch_optional(&mut *tx),
    )
    .await?;
    let Some(was_default) = current else {
        return Ok(None);
    };
    let now_default = match is_default {
        Some(true) if !was_default => {
            clear_default(&mut tx, t, user_id).await?;
            true
        }
        // Handing the default on: clear it here first so the partial unique index
        // never sees two defaults, then promote the oldest other one.
        Some(false) if was_default => {
            bounded(
                t,
                sqlx::query!(
                    "UPDATE addresses SET is_default = false WHERE id = $1 AND user_id = $2",
                    id,
                    user_id
                )
                .execute(&mut *tx),
            )
            .await?;
            !promote_oldest(&mut tx, t, user_id, id).await?
        }
        _ => was_default,
    };
    let text = relocation.as_ref().map(|r| r.text);
    let r = bounded(
        t,
        sqlx::query!(
            "UPDATE addresses SET name = COALESCE($3, name), street = COALESCE($4, street), city = COALESCE($5, city), postcode = COALESCE($6, postcode), country = COALESCE($7, country), lat = COALESCE($8, lat), lng = COALESCE($9, lng), is_default = $10 WHERE id = $1 AND user_id = $2 RETURNING id, name, street, city, postcode, country, is_default, lat, lng",
            id,
            user_id,
            name,
            text.map(|q| q.street.as_str()),
            text.map(|q| q.city.as_str()),
            text.map(|q| q.postcode.as_str()),
            text.map(|q| q.country.as_str()),
            relocation.as_ref().map(|r| r.location.lat()),
            relocation.as_ref().map(|r| r.location.lng()),
            now_default
        )
        .fetch_one(&mut *tx),
    )
    .await?;
    bounded(t, tx.commit()).await?;
    address(
        r.id,
        r.name,
        r.street,
        r.city,
        r.postcode,
        r.country,
        r.is_default,
        r.lat,
        r.lng,
    )
    .map(Some)
}

/// Deletes one of the caller's addresses; when it was the default, the oldest remaining
/// one becomes the default. `false` when it is unknown or someone else's.
pub async fn delete(
    pool: &PgPool,
    t: Duration,
    user_id: Uuid,
    id: Uuid,
) -> Result<bool, StoreError> {
    let Some(mut tx) = begin_locked(pool, t, user_id).await? else {
        return Ok(false);
    };
    let deleted = bounded(
        t,
        sqlx::query_scalar!(
            "DELETE FROM addresses WHERE id = $1 AND user_id = $2 RETURNING is_default",
            id,
            user_id
        )
        .fetch_optional(&mut *tx),
    )
    .await?;
    let Some(was_default) = deleted else {
        return Ok(false);
    };
    if was_default {
        promote_oldest(&mut tx, t, user_id, id).await?;
    }
    bounded(t, tx.commit()).await?;
    Ok(true)
}
