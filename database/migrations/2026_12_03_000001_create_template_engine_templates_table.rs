use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("template_engine_templates").await? {
        return Err(laravel::Error::msg(
            "laravel-template-engine can't create the table `template_engine_templates`: a table with that name \
             already exists. Rename or drop it, then run `laravel migrate` again.",
        ));
    }
    tx.schema()
        .create("template_engine_templates", |table| {
            table.id();
            table.string("type_key").length(191);
            table.string("kind").length(16);
            table.string("name");
            table.boolean("is_active").default(true);
            table.json("content");
            table.json("settings");
            table.timestamps();
            table.index(["type_key", "kind", "is_active"]);
        })
        .await
}
