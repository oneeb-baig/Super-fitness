use laravel::db::{self, col};
use laravel::http::UploadedFile;
use laravel::model::__serde::Serialize;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::view::View;

use crate::models::{Blog, Category, MediaAsset, Product, ProductImage};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadMediaInput {
    #[validate(required, image, max_kilobytes(5120))]
    file: UploadedFile,
    #[validate(required, one_of(["public", "private"]))]
    visibility: String,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct MediaLibraryItem {
    id: i64,
    public_url: Option<String>,
    preview_url: String,
    visibility: String,
    mime_type: String,
    size_bytes: i64,
}

/// The public Astro origin used only for previews of Astro-owned `/images/...`
/// assets. The stored content URL remains unchanged for Astro to consume.
fn frontend_url() -> String {
    let config = laravel::config();
    let configured = config
        .get::<crate::FrontendConfig>()
        .and_then(|config| config.url.clone())
        .map(|url| url.trim().trim_end_matches('/').to_owned())
        .filter(|url| !url.is_empty())
        .filter(|url| url.starts_with("http://") || url.starts_with("https://"));

    configured.unwrap_or_else(|| config.app.url.clone())
}

fn library_item(asset: MediaAsset, frontend_url: &str) -> MediaLibraryItem {
    let id = asset.id;
    let is_public = asset.visibility == "public";
    let public_url = if is_public { asset.public_url } else { None };
    let preview_url = if is_public {
        public_url
            .as_deref()
            .map(|url| {
                if url.starts_with("/images/") {
                    format!("{frontend_url}{url}")
                } else {
                    url.to_owned()
                }
            })
            .unwrap_or_else(|| format!("/media/{id}"))
    } else {
        format!("/admin/media/{id}/preview")
    };

    MediaLibraryItem {
        id,
        public_url,
        preview_url,
        visibility: asset.visibility,
        mime_type: asset.mime_type,
        size_bytes: asset.size_bytes,
    }
}

/// Store an uploaded image and record its public or private media metadata.
pub async fn store_upload(
    file: &laravel::http::UploadedFile,
    visibility: &str,
) -> laravel::Result<MediaAsset> {
    let disk_name = match visibility {
        "public" => "public",
        "private" => "local",
        _ => {
            return Err(laravel::abort_with(
                422,
                "Visibility must be either public or private.",
            ));
        }
    };
    let size_bytes = i64::try_from(file.size())
        .map_err(|_| laravel::abort_with(413, "The uploaded file is too large."))?;
    let mime_type = file
        .content_type()
        .or_else(|| file.client_content_type())
        .unwrap_or("application/octet-stream")
        .to_owned();

    // put_file generates a random 40-character server-side name and appends
    // the extension detected from the file contents when one is available.
    let path = storage::disk(disk_name)?.put_file("media", file).await?;

    let result = async {
        let public_url = if visibility == "public" {
            Some(storage::disk("public")?.url(&path).await?)
        } else {
            None
        };

        MediaAsset::create()
            .disk(disk_name)
            .path(path.clone())
            .visibility(visibility)
            .mime_type(mime_type)
            .public_url(public_url)
            .size_bytes(size_bytes)
            .await
    }
    .await;

    match result {
        Ok(asset) => Ok(asset),
        Err(error) => {
            // Do not leave an orphaned object when its metadata cannot be saved.
            // If cleanup also fails, return that error instead of hiding it.
            let disk = storage::disk(disk_name)?;
            disk.delete(&path).await?;
            Err(error)
        }
    }
}

pub async fn index() -> laravel::Result<View> {
    let media = MediaAsset::query()
        .order_by(MediaAsset::created_at.desc())
        .order_by(MediaAsset::id.desc())
        .get()
        .await?;
    let frontend_url = frontend_url();
    let media = media
        .into_iter()
        .map(|asset| library_item(asset, &frontend_url))
        .collect::<Vec<_>>();

    Ok(view(
        "admin.media.index",
        data! {
            page => "media",
            media,
        },
    ))
}

pub async fn library() -> laravel::Result<Json<Vec<MediaLibraryItem>>> {
    let media = MediaAsset::query()
        .order_by(MediaAsset::created_at.desc())
        .order_by(MediaAsset::id.desc())
        .get()
        .await?;

    let frontend_url = frontend_url();
    Ok(Json(
        media
            .into_iter()
            .map(|asset| library_item(asset, &frontend_url))
            .collect(),
    ))
}

pub async fn store(Valid(form): Valid<UploadMediaInput>) -> laravel::Result<Redirect> {
    store_upload(&form.file, &form.visibility).await?;

    Ok(Redirect::to("/admin/media").with("status", "Media uploaded."))
}

pub async fn store_library_upload(
    Valid(form): Valid<UploadMediaInput>,
) -> laravel::Result<Json<MediaLibraryItem>> {
    let asset = store_upload(&form.file, &form.visibility).await?;
    let frontend_url = frontend_url();
    Ok(Json(library_item(asset, &frontend_url)))
}

/// Serve an authenticated inline preview for the CMS image library.
/// Unlike `download`, this response can be rendered by an `<img>` element.
pub async fn preview(Params(id): Params<i64>) -> laravel::Result<FileResponse> {
    let media = MediaAsset::find_or_fail(id).await?;

    storage::disk(&media.disk)?.response(&media.path)
}

pub async fn download(Params(id): Params<i64>) -> laravel::Result<FileResponse> {
    let media = MediaAsset::find_or_fail(id).await?;

    storage::disk(&media.disk)?.download(&media.path)
}

/// Serve only explicitly public media to anonymous visitors.
///
/// Private assets use the authenticated admin preview route instead. Returning
/// 404 for private assets avoids revealing whether a private ID exists.
pub async fn public_download(Params(id): Params<i64>) -> laravel::Result<FileResponse> {
    let media = MediaAsset::find_or_fail(id).await?;
    if media.visibility != "public" {
        return Err(laravel::abort_with(404, "Media not found."));
    }

    storage::disk(&media.disk)?.response(&media.path)
}

async fn media_in_use(id: i64) -> laravel::Result<bool> {
    let product_images = ProductImage::query()
        .filter(ProductImage::media_asset_id.eq(id))
        .count()
        .await?;
    let category_images = Category::query()
        .filter(Category::image_media_id.eq(id))
        .count()
        .await?;
    let og_images = Product::query()
        .filter(Product::og_image_media_id.eq(id))
        .count()
        .await?;
    let blog_images = Blog::query()
        .filter(Blog::image_media_id.eq(id))
        .count()
        .await?;

    Ok(product_images > 0 || category_images > 0 || og_images > 0 || blog_images > 0)
}

async fn ensure_media_unreferenced(id: i64) -> laravel::Result<()> {
    if media_in_use(id).await? {
        return Err(laravel::abort_with(
            409,
            "This media is in use by a product, category, blog, or Open Graph image and cannot be deleted.",
        ));
    }
    Ok(())
}

/// Move the object to a same-disk trash path, delete its metadata transactionally,
/// and then remove the trash object. If the database operation fails, the original
/// file restoration is attempted and failures are surfaced. A missing object is
/// allowed so stale metadata can be removed.
pub async fn delete_asset_and_file(asset: MediaAsset) -> laravel::Result<()> {
    let disk = storage::disk(&asset.disk)?;
    let path = asset.path.clone();
    let asset_id = asset.id;
    ensure_media_unreferenced(asset_id).await?;
    let trash_path = format!("{path}.trash-{}", laravel::str::random(16));
    let moved = disk.exists(&path).await?;
    if moved {
        disk.move_to(&path, &trash_path).await?;
    }

    let result = db::transaction(async |_| {
        // Recheck inside the transaction so a concurrent attachment cannot be
        // silently nulled by a foreign-key action after the file is moved.
        ensure_media_unreferenced(asset_id).await?;
        db::table("media_assets")
            .filter(col("id").eq(asset_id))
            .delete()
            .await?;
        Ok(())
    })
    .await;

    if let Err(error) = result {
        if moved {
            disk.move_to(&trash_path, &path).await.map_err(|_| {
                laravel::abort_with(
                    500,
                    format!(
                        "Media deletion failed and the original file could not be restored. Cleanup reference: {trash_path}."
                    ),
                )
            })?;
        }
        return Err(error);
    }

    if moved {
        disk.delete(&trash_path).await.map_err(|_| {
            laravel::abort_with(
                500,
                format!(
                    "Media metadata was deleted, but file cleanup failed. Retry cleanup for {trash_path}."
                ),
            )
        })?;
    }

    Ok(())
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let media = MediaAsset::find_or_fail(id).await?;
    if media_in_use(id).await? {
        return Ok(Redirect::to("/admin/media").with(
            "error",
            "This media is in use by a product, category, blog, or Open Graph image and cannot be deleted.",
        ));
    }

    delete_asset_and_file(media).await?;

    Ok(Redirect::to("/admin/media").with("status", "Media deleted."))
}
