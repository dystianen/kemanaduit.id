//! Bot texts for `#grup` tags.

use super::Lang;

fn tag_list(groups: &[String]) -> String {
    groups
        .iter()
        .map(|g| format!("#{}", crate::parser::group_tag::squash(g)))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn unknown(lang: Lang, tag: &str, groups: &[String]) -> String {
    let list = tag_list(groups);
    match lang {
        Lang::Id => {
            format!("Grup #{tag} tidak ditemukan.\nGrupmu: {list}\nContoh: bakso 20rb #keluarga")
        }
        Lang::En => {
            format!("No group matches #{tag}.\nYour groups: {list}\nExample: lunch 20k #family")
        }
    }
}

pub fn ambiguous(lang: Lang, tag: &str, groups: &[String]) -> String {
    let list = tag_list(groups);
    match lang {
        Lang::Id => format!("#{tag} cocok dengan beberapa grup. Pakai nama lebih lengkap: {list}"),
        Lang::En => format!("#{tag} matches more than one group. Use a fuller name: {list}"),
    }
}
