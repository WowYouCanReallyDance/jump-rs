use crate::error::AppResult;
use crate::output::print_table;
use crate::store::Store;

pub fn run(store: &Store) -> AppResult<()> {
    let rows = store.rows();
    if rows.is_empty() {
        println!("（暂无标记，可用 `jump -m <tag> <path>` 添加）");
        return Ok(());
    }

    let rows = rows
        .into_iter()
        .map(|(tag, path, heat)| vec![tag, path, heat.to_string()])
        .collect();
    print_table(&["TAG", "PATH", "HEAT"], rows);
    Ok(())
}
