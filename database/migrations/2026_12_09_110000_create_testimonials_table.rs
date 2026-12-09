use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("testimonials", |table| {
            table.id();
            table.string("name");
            table.string("role").nullable();
            table.string("company").nullable();
            table.string("avatar").nullable();
            table.json("content");
            table.tiny_integer("rating").unsigned().nullable();
            table.integer("order").unsigned().default(0);
            table.boolean("is_active").default(true).index();
            table.timestamps();
        })
        .await
}
