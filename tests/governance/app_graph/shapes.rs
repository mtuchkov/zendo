//! The fields of the structs and of the variants of the enums of the code, each with the node of
//! its type (issue #254): the links of a field chain (`Reads::chain`) and the types of the names
//! that a pattern binds (`bindings.rs`).

use std::collections::BTreeMap;

use super::nodes::{Index, Source, inner_path, walk};

/// The fields of a struct or of a variant, in their order: the name, or the number of a tuple
/// field, with the node of its type.
pub type Fields = Vec<(String, Option<usize>)>;

/// The fields of each struct, under its node and an empty name, and of each variant of an enum,
/// under its node and the name of the variant.
#[derive(Default)]
pub struct Shapes(BTreeMap<(usize, String), Fields>);

impl Shapes {
    pub fn of(index: &Index, sources: &[Source]) -> Self {
        let mut shapes = Self::default();
        for source in sources {
            walk(&source.tree.items, &source.module, &mut |item, module| {
                let place = |ident: &syn::Ident| index.place(module, &ident.to_string());
                let typed = |node: Option<usize>, name: String, fields: &syn::Fields| {
                    node.map(|n| ((n, name), fields_of(index, module, fields)))
                };
                let found: Vec<_> = match item {
                    syn::Item::Struct(s) => typed(place(&s.ident), String::new(), &s.fields)
                        .into_iter()
                        .collect(),
                    syn::Item::Enum(e) => e
                        .variants
                        .iter()
                        .filter_map(|v| typed(place(&e.ident), v.ident.to_string(), &v.fields))
                        .collect(),
                    _ => Vec::new(),
                };
                shapes.0.extend(found);
            });
        }
        shapes
    }

    /// The fields of the struct `node`, with an empty `variant`, or of its variant `variant`.
    pub fn fields(&self, node: usize, variant: String) -> Option<&Fields> {
        self.0.get(&(node, variant))
    }

    /// The fields of each struct whose type is a node, by name: the links of a field chain.
    pub fn of_structs(&self) -> BTreeMap<usize, BTreeMap<String, usize>> {
        let structs = self.0.iter().filter(|((_, variant), _)| variant.is_empty());
        let typed = |fields: &Fields| {
            let named = fields
                .iter()
                .filter_map(|(name, node)| Some((name.clone(), (*node)?)));
            named.collect()
        };
        structs
            .map(|((node, _), fields)| (*node, typed(fields)))
            .collect()
    }
}

fn fields_of(index: &Index, module: &[String], fields: &syn::Fields) -> Fields {
    let field = |(n, f): (usize, &syn::Field)| {
        let name = f.ident.as_ref().map(ToString::to_string);
        let node = inner_path(&f.ty).and_then(|path| index.resolve(module, &path, None));
        (name.unwrap_or_else(|| n.to_string()), node)
    };
    fields.iter().enumerate().map(field).collect()
}
