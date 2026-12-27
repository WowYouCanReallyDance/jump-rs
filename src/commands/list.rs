use crate::error::AppResult;
use crate::i18n;
use crate::output::print_table;
use crate::store::Store;

pub fn run(store: &Store) -> AppResult<()> {
    let rows = store.rows();
    if rows.is_empty() {
        println!("{}", i18n::t("list.empty"));
        return Ok(());
    }

    let rows = rows
        .into_iter()
        .map(|(tag, path, heat)| vec![tag, path, heat.to_string()])
        .collect();
    let headers = [
        i18n::t("list.header.tag"),
        i18n::t("list.header.path"),
        i18n::t("list.header.heat"),
    ];
    print_table(&headers, rows);
    Ok(())
}
