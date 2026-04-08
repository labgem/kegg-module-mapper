use std::collections::HashSet;

mod module;

fn main() {
    let module_definition = "-(K01,K02)".to_string();
    let ko_set = HashSet::new();
    let result = module::evaluate::match_kegg_module(&ko_set, &module_definition);
    assert!(result);
//     let module_definition = "(K01647,K05942,K01659) (K01681,K27802,K01682) (K00031,K00030)
// ((K00164+K00658,K01616)+K00382,K00174+K00175-K00177-K00176)
// (K01902+K01903,K01899+K01900,K18118)
// (K00234+K00235+K00236+(K00237,K25801),K00239+K00240+K00241-(K00242,K18859,K18860),K00244+K00245+K00246-K00247)
// (K01676,K01679,K01677+K01678)
// (K00026,K00025,K00024,K00116)".to_string();
//     let ko_list: Vec<String> = vec![
//         "K01647".to_string(),
//         "K27802".to_string(),
//         "K00030".to_string(),
//         "K00164".to_string(),
//         "K00658".to_string(),
//         "K00382".to_string(),
//         "K01902".to_string(),
//         "K01903".to_string(),
//         "K00239".to_string(),
//         "K00240".to_string(),
//         "K00241".to_string(),
//         "K01679".to_string(),
//         "K00024".to_string()
//     ];
//     let ko_set = module::evaluate::hashset_string(&ko_list);
//     let result = module::evaluate::match_kegg_module(&ko_set, &module_definition);
//     assert!(result);

}
