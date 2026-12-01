use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title").length(120);
            table.text("notes").nullable();
            table.string("status").length(20);
            table.timestamps();
            table.index(["user_id", "id"]);
        })
        .await
}
