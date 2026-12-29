mod common;

use app::models::{
    Experience as ExperienceModel, Project as ProjectModel, ProjectImage as ProjectImageModel,
    ProjectLink as ProjectLinkModel, SkillCategory, Tool,
};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn guests_cannot_manage_projects(app: Application) {
    app.get("/projects").await.assert_redirect();
    app.get("/projects/create").await.assert_redirect();
    app.post("/projects").form([("title", "x")]).await.assert_redirect();
}

#[laravel::test]
async fn admin_project_pages_render_with_tools_and_media(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let category = create!(SkillCategory {
        name: "Frontend",
        display_order: 1,
    })
    .await?;
    let tool = create!(Tool {
        category_id: category.id,
        name: "Svelte",
        icon_url: "https://example.com/svelte.svg",
    })
    .await?;
    let experience = create!(ExperienceModel {
        company_name: "PT Contoh",
        role_title: "Frontend Engineer",
        employment_type: "Penuh waktu",
        start_date: date(2024, 1, 1),
        end_date: None,
        description: "Membangun produk web.",
    })
    .await?;
    let project = create!(ProjectModel {
        title: "Proyek Contoh",
        slug: "proyek-contoh",
        overview: "Ringkasan",
        description: "Deskripsi",
        start_date: date(2024, 1, 1),
        end_date: None,
        is_featured: true,
        experience_id: Some(experience.id),
    })
    .await?;
    project.tools().attach(tool.id).await?;
    create!(ProjectLinkModel {
        project_id: project.id,
        label: "Demo",
        url: "https://example.com/demo",
    })
    .await?;
    create!(ProjectImageModel {
        project_id: project.id,
        image_url: "https://example.com/cover.png",
        caption: Some("Cover"),
        is_cover: true,
        display_order: 0,
    })
    .await?;

    app.get("/projects")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/projects/Index")
        .has_count("projects", 1)
        .equals("projects.0.slug", "proyek-contoh");

    app.get("/projects/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/projects/Form")
        .has("project")
        .has_count("tools", 1)
        .has_count("experiences", 1);

    app.get("/projects/proyek-contoh/edit")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/projects/Form")
        .equals("project.title", "Proyek Contoh")
        .has_count("project.tools", 1)
        .has_count("project.links", 1)
        .has_count("project.images", 1);

    Ok(())
}

#[laravel::test]
async fn users_can_create_and_update_a_project_with_tools(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let category = create!(SkillCategory {
        name: "Frontend",
        display_order: 1,
    })
    .await?;
    let svelte = create!(Tool {
        category_id: category.id,
        name: "Svelte",
        icon_url: "https://example.com/svelte.svg",
    })
    .await?;
    let typescript = create!(Tool {
        category_id: category.id,
        name: "TypeScript",
        icon_url: "https://example.com/ts.svg",
    })
    .await?;
    let svelte_id = svelte.id.to_string();
    let typescript_id = typescript.id.to_string();

    app.post("/projects")
        .acting_as(&user)
        .from("/projects/create")
        .form([
            ("title", "Proyek Baru"),
            ("slug", "proyek-baru"),
            ("overview", "Ringkasan proyek baru"),
            ("description", "Deskripsi lengkap proyek baru."),
            ("start_date", "2024-01-15"),
            ("end_date", ""),
            ("is_featured", "1"),
            ("experience_id", ""),
            ("tool_ids[]", svelte_id.as_str()),
            ("tool_ids[]", typescript_id.as_str()),
        ])
        .await
        .assert_redirect_to("/projects/proyek-baru/edit");

    let project = ProjectModel::query()
        .filter(ProjectModel::slug.eq("proyek-baru"))
        .first()
        .await?
        .expect("project was created");
    assert_eq!(project.title, "Proyek Baru");
    assert!(project.is_featured);
    assert!(project.experience_id.is_none());
    assert_eq!(project.tools().get().await?.len(), 2);

    app.put("/projects/proyek-baru")
        .acting_as(&user)
        .from("/projects/proyek-baru/edit")
        .form([
            ("title", "Proyek Diperbarui"),
            ("slug", "proyek-diperbarui"),
            ("overview", "Ringkasan diperbarui"),
            ("description", "Deskripsi diperbarui."),
            ("start_date", "2024-01-15"),
            ("end_date", "2024-12-31"),
            ("experience_id", ""),
            ("tool_ids[]", typescript_id.as_str()),
        ])
        .await
        .assert_redirect_to("/projects/proyek-diperbarui/edit");

    let updated = ProjectModel::query()
        .filter(ProjectModel::id.eq(project.id))
        .first()
        .await?
        .expect("project still exists");
    assert_eq!(updated.title, "Proyek Diperbarui");
    assert_eq!(updated.slug, "proyek-diperbarui");
    assert!(!updated.is_featured);
    assert!(updated.end_date.is_some());
    let tools = updated.tools().get().await?;
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].name, "TypeScript");

    Ok(())
}

#[laravel::test]
async fn project_links_and_images_can_be_managed(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let disk = storage::fake("s3")?;
    let project = create!(ProjectModel {
        title: "Proyek Media",
        slug: "proyek-media",
        overview: "Ringkasan",
        description: "Deskripsi",
        start_date: date(2024, 1, 1),
        end_date: None,
        is_featured: false,
        experience_id: None,
    })
    .await?;

    app.post("/projects/proyek-media/links")
        .acting_as(&user)
        .from("/projects/proyek-media/edit")
        .form([("label", "Demo"), ("url", "https://example.com/demo")])
        .await
        .assert_redirect_to("/projects/proyek-media/edit");

    app.post("/projects/proyek-media/images")
        .acting_as(&user)
        .from("/projects/proyek-media/edit")
        .form([("caption", "Tanpa gambar")])
        .await
        .assert_redirect_back()
        .assert_invalid_in("image", &["image"]);

    app.post("/projects/proyek-media/images")
        .acting_as(&user)
        .from("/projects/proyek-media/edit")
        .attach("image", Attachment::fake_image("first.png", 16, 16))
        .form([("caption", "Gambar pertama"), ("display_order", "0"), ("is_cover", "1")])
        .await
        .assert_redirect_to("/projects/proyek-media/edit");

    app.post("/projects/proyek-media/images")
        .acting_as(&user)
        .from("/projects/proyek-media/edit")
        .attach("image", Attachment::fake_image("second.png", 16, 16))
        .form([("caption", "Gambar kedua"), ("display_order", "1"), ("is_cover", "1")])
        .await
        .assert_redirect_to("/projects/proyek-media/edit");

    let links = ProjectLinkModel::query()
        .filter(ProjectLinkModel::project_id.eq(project.id))
        .get()
        .await?;
    assert_eq!(links.len(), 1);

    let images = ProjectImageModel::query()
        .filter(ProjectImageModel::project_id.eq(project.id))
        .order_by(ProjectImageModel::display_order.asc())
        .get()
        .await?;
    assert_eq!(images.len(), 2);
    assert!(!images[0].is_cover);
    assert!(images[1].is_cover);
    let cover_count = images.iter().filter(|image| image.is_cover).count();
    assert_eq!(cover_count, 1);

    for image in &images {
        assert!(
            image.image_url.contains("/s3/files/project-images/"),
            "unexpected image URL: {}",
            image.image_url
        );
        let image_path = image.image_path.as_deref().expect("image path is stored");
        assert!(image_path.starts_with("files/project-images/"));
        disk.assert_exists(image_path).await;
    }

    let first_path = images[0].image_path.clone().expect("first image path");
    let second = images[1].clone();
    let second_path = second.image_path.clone().expect("second image path");

    app.put(format!("/projects/proyek-media/images/{}", second.id))
        .acting_as(&user)
        .from("/projects/proyek-media/edit")
        .form([
            ("caption", "Keterangan diperbarui"),
            ("display_order", "5"),
            ("is_cover", "1"),
        ])
        .await
        .assert_redirect_to("/projects/proyek-media/edit");

    let updated_image = ProjectImageModel::query()
        .filter(ProjectImageModel::id.eq(second.id))
        .first()
        .await?
        .expect("image still exists");
    assert_eq!(updated_image.caption.as_deref(), Some("Keterangan diperbarui"));
    assert_eq!(updated_image.display_order, 5);
    assert_eq!(updated_image.image_url, second.image_url);
    assert_eq!(updated_image.image_path.as_deref(), Some(second_path.as_str()));
    disk.assert_exists(&second_path).await;

    app.put(format!("/projects/proyek-media/images/{}", second.id))
        .acting_as(&user)
        .from("/projects/proyek-media/edit")
        .attach("image", Attachment::fake_image("replacement.png", 16, 16))
        .form([
            ("caption", "Keterangan diperbarui"),
            ("display_order", "5"),
            ("is_cover", "1"),
        ])
        .await
        .assert_redirect_to("/projects/proyek-media/edit");

    let replaced_image = ProjectImageModel::query()
        .filter(ProjectImageModel::id.eq(second.id))
        .first()
        .await?
        .expect("image still exists");
    assert_ne!(replaced_image.image_url, second.image_url);
    let replacement_path = replaced_image.image_path.as_deref().expect("replacement image path");
    assert_ne!(replacement_path, second_path.as_str());
    disk.assert_missing(&second_path).await;
    disk.assert_exists(replacement_path).await;

    app.delete(format!("/projects/proyek-media/images/{}", second.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/projects/proyek-media/edit");
    disk.assert_missing(replacement_path).await;
    disk.assert_exists(&first_path).await;

    app.delete(format!("/projects/proyek-media/links/{}", links[0].id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/projects/proyek-media/edit");

    let images = ProjectImageModel::query()
        .filter(ProjectImageModel::project_id.eq(project.id))
        .filter(ProjectImageModel::deleted_at.is_null())
        .get()
        .await?;
    assert_eq!(images.len(), 1);
    let links = ProjectLinkModel::query()
        .filter(ProjectLinkModel::project_id.eq(project.id))
        .filter(ProjectLinkModel::deleted_at.is_null())
        .get()
        .await?;
    assert!(links.is_empty());

    Ok(())
}

#[laravel::test]
async fn project_deletion_behaviour(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let disk = storage::fake("s3")?;
    disk.put("files/project-images/proyek-cms.png", "cover").await?;
    let category = create!(SkillCategory {
        name: "Frontend",
        display_order: 1,
    })
    .await?;
    let tool = create!(Tool {
        category_id: category.id,
        name: "Svelte",
        icon_url: "https://example.com/svelte.svg",
    })
    .await?;
    let project = create!(ProjectModel {
        title: "Proyek CMS",
        slug: "proyek-publik",
        overview: "Ringkasan proyek",
        description: "Deskripsi proyek",
        start_date: date(2024, 1, 1),
        end_date: None,
        is_featured: true,
        experience_id: None,
    })
    .await?;
    project.tools().attach(tool.id).await?;
    create!(ProjectLinkModel {
        project_id: project.id,
        label: "Demo",
        url: "https://example.com/demo",
    })
    .await?;
    create!(ProjectImageModel {
        project_id: project.id,
        image_url: "https://example.com/cover.png",
        image_path: Some("files/project-images/proyek-cms.png".to_string()),
        caption: None,
        is_cover: true,
        display_order: 0,
    })
    .await?;

    app.get("/projects/proyek-publik").await.assert_status(405);
    app.get("/projects/tidak-ada").await.assert_status(405);

    app.delete("/projects/proyek-publik")
        .acting_as(&user)
        .await
        .assert_redirect_to("/projects");

    let deleted = ProjectModel::query()
        .filter(ProjectModel::id.eq(project.id))
        .first()
        .await?
        .expect("project still exists");
    assert!(deleted.deleted_at.is_some());
    assert!(deleted.tools().get().await?.is_empty());

    let links = ProjectLinkModel::query()
        .filter(ProjectLinkModel::project_id.eq(project.id))
        .get()
        .await?;
    assert!(links.iter().all(|link| link.deleted_at.is_some()));
    let images = ProjectImageModel::query()
        .filter(ProjectImageModel::project_id.eq(project.id))
        .get()
        .await?;
    assert!(images.iter().all(|image| image.deleted_at.is_some()));
    disk.assert_missing("files/project-images/proyek-cms.png").await;

    app.get("/projects/proyek-publik").await.assert_status(405);

    Ok(())
}

#[laravel::test]
async fn projects_validate_unique_slug(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    create!(ProjectModel {
        title: "Sudah Ada",
        slug: "sudah-ada",
        overview: "Ringkasan",
        description: "Deskripsi",
        start_date: date(2024, 1, 1),
        end_date: None,
        is_featured: false,
        experience_id: None,
    })
    .await?;

    app.post("/projects")
        .acting_as(&user)
        .from("/projects/create")
        .form([
            ("title", "Duplikat"),
            ("slug", "sudah-ada"),
            ("overview", ""),
            ("description", ""),
            ("start_date", "2024-01-01"),
            ("end_date", ""),
        ])
        .await
        .assert_redirect_back_with_errors(&["slug", "overview", "description"]);

    app.assert_database_count("projects", 1).await;

    Ok(())
}
