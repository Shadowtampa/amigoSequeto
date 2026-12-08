use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("grupos", |table| {
            table.id();
            table.string("nome");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("pessoas", |table| {
            table.id();
            table.string("nome");
            table.string("whatsapp").nullable();
            table.string("foto").nullable();
            table.text("presentes").nullable();
            table.foreign_id("grupo_id").nullable().references("grupos").null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("eventos", |table| {
            table.id();
            table.string("nome");
            table.date("data");
            table.integer("preco_limite");
            table.timestamp("sorteado_em").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("participacoes", |table| {
            table.id();
            table.foreign_id("evento_id").references("eventos").cascade_on_delete();
            table.foreign_id("pessoa_id").references("pessoas").cascade_on_delete();
            table.foreign_id("amigo_id").nullable().references("pessoas").null_on_delete();
            table.string("token").nullable().unique();
            table.timestamp("aberto_em").nullable();
            table.timestamps();
            table.unique(["evento_id", "pessoa_id"]);
        })
        .await?;

    tx.schema()
        .create("ajustes", |table| {
            table.id();
            table.string("foto_familia").nullable();
            table.timestamps();
        })
        .await
}
