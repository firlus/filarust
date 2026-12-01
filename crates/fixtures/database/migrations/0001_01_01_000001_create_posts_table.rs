use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.big_integer("author_id").nullable().index();
            table.string("title");
            table.text("content").nullable();
            table.boolean("is_published").default(false);
            table.integer("rating").default(0);
            table.timestamps();
        })
        .await
}
