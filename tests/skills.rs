mod common;

use app::models::{Project as ProjectModel, SkillCategory as CategoryModel, Tool as ToolModel};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn guests_cannot_manage_skills(app: Application) {
    app.get("/skills/categories").await.assert_redirect();
    app.get("/skills/tools").await.assert_redirect();
    app.post("/skills/categories")
        .form([("name", "Frontend")])
        .await
        .assert_redirect();
}

#[laravel::test]
async fn admin_skill_pages_render(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let category = create!(CategoryModel {
        name: "Frontend",
        display_order: 1,
    })
    .await?;
    let tool = create!(ToolModel {
        category_id: category.id,
        name: "Svelte",
        icon_url: "https://example.com/svelte.svg",
    })
    .await?;

    app.get("/skills/categories")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/skills/categories/Index")
        .has_count("categories", 1)
        .equals("categories.0.name", "Frontend");

    app.get("/skills/categories/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/skills/categories/Form");

    app.get(format!("/skills/categories/{}/edit", category.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/skills/categories/Form")
        .equals("category.name", "Frontend");

    app.get("/skills/tools")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/skills/tools/Index")
        .has_count("tools", 1)
        .equals("tools.0.name", "Svelte")
        .equals("tools.0.category.name", "Frontend");

    app.get("/skills/tools/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/skills/tools/Form")
        .has_count("categories", 1);

    app.get(format!("/skills/tools/{}/edit", tool.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/skills/tools/Form")
        .equals("tool.name", "Svelte");

    Ok(())
}

#[laravel::test]
async fn categories_and_tools_crud_and_cascade_soft_delete(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let disk = storage::fake("s3")?;

    app.post("/skills/categories")
        .acting_as(&user)
        .from("/skills/categories/create")
        .form([("name", "Frontend"), ("display_order", "2")])
        .await
        .assert_redirect_to("/skills/categories");

    let category = CategoryModel::query()
        .filter(CategoryModel::name.eq("Frontend"))
        .first()
        .await?
        .expect("category was created");
    assert_eq!(category.display_order, 2);
    let category_id = category.id.to_string();

    app.put(format!("/skills/categories/{}", category.id))
        .acting_as(&user)
        .from("/skills/categories")
        .form([("name", "Frontend & UI"), ("display_order", "3")])
        .await
        .assert_redirect_to("/skills/categories");

    let updated = CategoryModel::query()
        .filter(CategoryModel::id.eq(category.id))
        .first()
        .await?
        .expect("category still exists");
    assert_eq!(updated.name, "Frontend & UI");
    assert_eq!(updated.display_order, 3);

    app.post("/skills/tools")
        .acting_as(&user)
        .from("/skills/tools/create")
        .attach("icon", Attachment::fake_image("svelte.png", 16, 16))
        .form([("category_id", category_id.as_str()), ("name", "Svelte")])
        .await
        .assert_redirect_to("/skills/tools");

    let tool = ToolModel::query()
        .filter(ToolModel::name.eq("Svelte"))
        .first()
        .await?
        .expect("tool was created");
    assert_eq!(tool.category_id, category.id);
    assert!(
        tool.icon_url.contains("/s3/files/tools/"),
        "unexpected icon URL: {}",
        tool.icon_url
    );
    let icon_path = tool.icon_path.as_deref().expect("icon path is stored");
    assert!(icon_path.starts_with("files/tools/"));
    disk.assert_exists(icon_path).await;
    let first_icon_path = icon_path.to_string();

    app.put(format!("/skills/tools/{}", tool.id))
        .acting_as(&user)
        .from("/skills/tools")
        .form([("category_id", category_id.as_str()), ("name", "Svelte 5")])
        .await
        .assert_redirect_to("/skills/tools");

    let updated_tool = ToolModel::query()
        .filter(ToolModel::id.eq(tool.id))
        .first()
        .await?
        .expect("tool still exists");
    assert_eq!(updated_tool.name, "Svelte 5");
    assert_eq!(updated_tool.icon_url, tool.icon_url);
    assert_eq!(updated_tool.icon_path.as_deref(), Some(first_icon_path.as_str()));
    disk.assert_exists(&first_icon_path).await;

    app.put(format!("/skills/tools/{}", tool.id))
        .acting_as(&user)
        .from("/skills/tools")
        .attach("icon", Attachment::fake_image("svelte-5.png", 16, 16))
        .form([("category_id", category_id.as_str()), ("name", "Svelte 5")])
        .await
        .assert_redirect_to("/skills/tools");

    let updated_tool = ToolModel::query()
        .filter(ToolModel::id.eq(tool.id))
        .first()
        .await?
        .expect("tool still exists");
    assert_ne!(updated_tool.icon_url, tool.icon_url);
    let new_icon_path = updated_tool.icon_path.as_deref().expect("icon path is stored");
    assert_ne!(new_icon_path, first_icon_path.as_str());
    disk.assert_missing(&first_icon_path).await;
    disk.assert_exists(new_icon_path).await;

    let project = create!(ProjectModel {
        title: "Proyek Terkait",
        slug: "proyek-terkait-skill",
        overview: "Ringkasan",
        description: "Deskripsi",
        start_date: date(2024, 1, 1),
        end_date: None,
        is_featured: false,
        experience_id: None,
    })
    .await?;
    project.tools().attach(updated_tool.id).await?;

    app.delete(format!("/skills/categories/{}", category.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/skills/categories");

    let category = CategoryModel::query()
        .filter(CategoryModel::id.eq(category.id))
        .first()
        .await?
        .expect("category still exists");
    assert!(category.deleted_at.is_some());

    let tool = ToolModel::query()
        .filter(ToolModel::id.eq(tool.id))
        .first()
        .await?
        .expect("tool still exists");
    assert!(tool.deleted_at.is_some());
    disk.assert_missing(new_icon_path).await;

    assert!(project.tools().get().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn skills_validation_rejects_duplicates_and_unknown_category(app: Application) -> laravel::Result<()> {
    let user = common::admin().await?;
    let category = create!(CategoryModel {
        name: "Frontend",
        display_order: 1,
    })
    .await?;
    create!(ToolModel {
        category_id: category.id,
        name: "Svelte",
        icon_url: "https://example.com/svelte.svg",
    })
    .await?;

    app.post("/skills/categories")
        .acting_as(&user)
        .from("/skills/categories/create")
        .form([("name", "Frontend"), ("display_order", "-1")])
        .await
        .assert_redirect_back_with_errors(&["name", "display_order"]);

    app.post("/skills/tools")
        .acting_as(&user)
        .from("/skills/tools/create")
        .attach("icon", Attachment::fake("icon.png", 1))
        .form([
            ("category_id", "00000000-0000-0000-0000-000000000000"),
            ("name", "Svelte"),
        ])
        .await
        .assert_redirect_back_with_errors(&["category_id", "name", "icon"]);

    app.assert_database_count("skill_categories", 1).await;
    app.assert_database_count("tools", 1).await;

    Ok(())
}
