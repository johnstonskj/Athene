//!
//! Provides help text, derived from the OWL specification for the OWL 2 Functional-Style Syntax;
//! specifically for the various functions and types of the functional-style syntax.
//!
//! ## Feature flags
#![doc = document_features::document_features!()]
//!

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;

use rdftk_iri::Name;
use serde::Deserialize;
use std::{
    collections::HashMap,
    fmt::{Display, Formatter, Result as FmtResult},
};

// ------------------------------------------------------------------------------------------------
// Public Types
// ------------------------------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct ItemHelp {
    #[serde(skip, default)]
    function_name: String,
    section: String,
    description: String,
    bnf: Option<String>,
    long_description: Option<String>,
    #[serde(default)]
    see_also: Vec<Name>,
}

#[derive(Debug, Deserialize)]
pub struct HelpContent {
    functions: HashMap<Name, ItemHelp>,
}

#[derive(Debug)]
pub struct TreeNode {
    name: Name,
    is_abstract: bool,
    children: Vec<TreeNode>,
}

// ------------------------------------------------------------------------------------------------
// Public Functions
// ------------------------------------------------------------------------------------------------

pub fn get_help_content() -> HelpContent {
    let mut content: HelpContent = toml::from_str(FUNCTION_HELP_CONTENT).unwrap();
    for (function_name, help) in content.functions.iter_mut() {
        help.function_name = function_name.to_string();
    }
    content
}

pub fn get_help_type_hierarchy_tree() -> Vec<TreeNode> {
    vec![
        TreeNode::child("Annotation"),
        TreeNode::abstract_parent(
            "Axiom",
            vec![
                TreeNode::child("Declaration"),
                TreeNode::child("DatatypeDefinition"),
                TreeNode::child("HasKey"),
                TreeNode::abstract_parent(
                    "ClassAxiom",
                    vec![
                        TreeNode::child("SubClassOf"),
                        TreeNode::child("EquivalentClasses"),
                        TreeNode::child("DisjointClass"),
                        TreeNode::child("DisjointUnion"),
                    ],
                ),
                TreeNode::abstract_parent(
                    "ObjectPropertyAxiom",
                    vec![
                        TreeNode::child("EquivalentObjectProperties"),
                        TreeNode::child("DisjointObjectProperties"),
                        TreeNode::child("SubObjectPropertyOf"),
                        TreeNode::child("ObjectPropertyDomain"),
                        TreeNode::child("ObjectPropertyRange"),
                        TreeNode::child("InverseObjectProperties"),
                    ],
                ),
                TreeNode::abstract_parent("DataPropertyAxiom", vec![]),
                TreeNode::abstract_parent("Assertion", vec![]),
                TreeNode::abstract_parent("AnnotationAxiom", vec![]),
            ],
        ),
        TreeNode::abstract_parent(
            "ClassExpression",
            vec![
                TreeNode::child("Class"),
                TreeNode::child("ObjectUnionOf"),
                TreeNode::child("ObjectComplementOf"),
                TreeNode::child("ObjectOneOf"),
                TreeNode::child("ObjectIntersectionOf"),
                TreeNode::child("ObjectAllValuesFrom"),
                TreeNode::child("ObjectHasSelf"),
                TreeNode::child("ObjectHasValue"),
                TreeNode::child("ObjectSomeValuesFrom"),
                TreeNode::child("ObjectMaxCardinality"),
                TreeNode::child("ObjectMinCardinality"),
                TreeNode::child("DataAllValuesFrom"),
                TreeNode::child("DataHasValue"),
                TreeNode::child("DataSomeValuesFrom"),
                TreeNode::child("DataMaxCardinality"),
                TreeNode::child("DataMinCardinality"),
                TreeNode::child("DataExactCardinality"),
            ],
        ),
        TreeNode::abstract_parent(
            "DataPropertyExpression",
            vec![TreeNode::child("DataProperty")],
        ),
        TreeNode::abstract_parent(
            "DataRange",
            vec![
                TreeNode::child("Datatype"),
                TreeNode::child("DataComplementOf"),
                TreeNode::child("DataUnionOf"),
                TreeNode::child("DataOneOf"),
                TreeNode::child("DatatypeRestriction"),
                TreeNode::child("DataIntersectionOf"),
            ],
        ),
        TreeNode::abstract_parent(
            "Entity",
            vec![
                TreeNode::child("Class"),
                TreeNode::child("ObjectProperty"),
                TreeNode::child("DataProperty"),
                TreeNode::child("Datatype"),
                TreeNode::child("NamedIndividual"),
            ],
        ),
        TreeNode::child("FacetRestriction"),
        TreeNode::abstract_parent(
            "Individual",
            vec![
                TreeNode::child("AnonymousIndividual"),
                TreeNode::child("NamedIndividual"),
            ],
        ),
        TreeNode::child("Literal"),
        TreeNode::abstract_parent(
            "ObjectPropertyExpression",
            vec![
                TreeNode::child("ObjectProperty"),
                TreeNode::child("InverseObjectProperty"),
            ],
        ),
        TreeNode::child("Ontology"),
        TreeNode::child("Prefix"),
    ]
}

// ------------------------------------------------------------------------------------------------
// Implementations ❯ HelpContent
// ------------------------------------------------------------------------------------------------

impl HelpContent {
    pub fn help_for_function(&self, function_name: &Name) -> Option<&ItemHelp> {
        self.functions.get(function_name)
    }
}

// ------------------------------------------------------------------------------------------------
// Implementations ❯ ItemHelp
// ------------------------------------------------------------------------------------------------

const FUNCTION_HELP_CONTENT: &str = include_str!("functions.toml");

impl Display for ItemHelp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        const HASH: char = '#';

        write!(
            f,
            "{HASH} Function {} (Section §{})

**Summary.** {}
",
            self.function_name,
            self.section_in_specification(),
            self.description()
        )?;

        if let Some(bnf) = self.syntax_in_bnf() {
            write!(
                f,
                "
{HASH}{HASH} Syntax

```bnf
{bnf}
```
"
            )?;
        }

        if let Some(long_description) = self.long_description() {
            write!(
                f,
                "
{HASH}{HASH} Description

{long_description}
"
            )?;
        }

        if self.has_cross_references() {
            write!(
                f,
                "
{HASH}{HASH} See Also

{}
",
                self.see_also()
                    .map(|s| format!("**{s}**"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )?;
        }

        write!(f, "
{HASH}{HASH} Source

Content from *[OWL 2 Web Ontology Language Structural Specification and Functional-Style Syntax (Second Edition)](https://www.w3.org/TR/owl2-syntax/)*; copyright © 2012 W3C® (MIT, ERCIM, Keio), All Rights Reserved. W3C liability, trademark and document use rules apply.
"
            )
    }
}

impl ItemHelp {
    pub fn section_in_specification(&self) -> &str {
        &self.section
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn syntax_in_bnf(&self) -> Option<&str> {
        self.bnf.as_deref()
    }

    pub fn long_description(&self) -> Option<&str> {
        self.long_description.as_deref()
    }

    pub fn see_also(&self) -> impl Iterator<Item = &Name> {
        self.see_also.iter()
    }

    pub fn has_cross_references(&self) -> bool {
        !self.see_also.is_empty()
    }
}

// ------------------------------------------------------------------------------------------------
// Implementations ❯ TreeNode
// ------------------------------------------------------------------------------------------------

impl TreeNode {
    pub(crate) fn new<S, I>(name: S, is_abstract: bool, children: I) -> Self
    where
        S: Into<String>,
        I: IntoIterator<Item = TreeNode>,
    {
        Self {
            name: Name::new_unchecked(name.into()),
            is_abstract,
            children: children.into_iter().collect(),
        }
    }

    pub(crate) fn abstract_parent<S, I>(name: S, children: I) -> Self
    where
        S: Into<String>,
        I: IntoIterator<Item = TreeNode>,
    {
        Self::new(name, true, children)
    }

    pub(crate) fn concrete_parent<S, I>(name: S, children: I) -> Self
    where
        S: Into<String>,
        I: IntoIterator<Item = TreeNode>,
    {
        Self::new(name, false, children)
    }

    pub(crate) fn child<S>(name: S) -> Self
    where
        S: Into<String>,
    {
        Self::new(name, false, Vec::default())
    }
}
