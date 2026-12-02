// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Python glue for spellbook-engine: `spellbook_engine.parse` and its types.
//! No logic lives here. Each value is the engine's answer, copied into Python.

use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyString;
use std::collections::HashMap;

create_exception!(
    spellbook_engine,
    SpellbookSyntaxError,
    PyValueError,
    "A document the SpellBlock syntax refuses. Carries `kind`, `line` and `column`."
);

/// One block: `{~ name ... ~}body{~~}` or `{~ name ... /~}`.
#[pyclass(frozen, module = "spellbook_engine")]
struct Block {
    /// The block name.
    #[pyo3(get)]
    name: String,
    /// 1-based line of the opening tag.
    #[pyo3(get)]
    line: usize,
    /// The body, or `None` for a self-closing block.
    #[pyo3(get)]
    body: Option<Py<Body>>,
    /// Every attribute in the order written, as `(kind, name, value)`.
    #[pyo3(get)]
    attrs: Vec<(&'static str, String, Option<String>)>,
    values: HashMap<String, String>,
    classes: Vec<String>,
    id: Option<String>,
}

#[pymethods]
impl Block {
    /// The value of `key`, or `default`. The last one written wins.
    #[pyo3(signature = (key, default=None))]
    fn get(&self, key: &str, default: Option<String>) -> Option<String> {
        self.values.get(key).cloned().or(default)
    }

    /// Whether the bare flag `key` is present.
    fn has_flag(&self, key: &str) -> bool {
        self.attrs
            .iter()
            .any(|(kind, name, _)| *kind == "flag" && name == key)
    }

    /// Every class once: `.name` shorthands first, then each `class="..."` word.
    fn classes(&self) -> Vec<String> {
        self.classes.clone()
    }

    /// The id: `id="..."` if written, else the first `#name`.
    fn id(&self) -> Option<String> {
        self.id.clone()
    }

    fn __repr__(&self) -> String {
        format!("Block(name={:?}, line={})", self.name, self.line)
    }
}

/// What sits between a block's opening tag and its `{~~}`.
#[pyclass(frozen, module = "spellbook_engine")]
struct Body {
    /// The body exactly as written, self-closing tags included.
    #[pyo3(get)]
    source: String,
    /// The body split: `str` for markdown, `Block` for a self-closing block.
    #[pyo3(get)]
    nodes: Vec<Py<PyAny>>,
}

/// Split a document into markdown (`str`) and blocks (`Block`), in order.
///
/// Raises `SpellbookSyntaxError` for a document the syntax refuses.
#[pyfunction]
fn parse(py: Python<'_>, source: &str) -> PyResult<Vec<Py<PyAny>>> {
    let document = engine::parse(source).map_err(|error| syntax_error(py, &error))?;
    nodes(py, &document.nodes)
}

fn nodes(py: Python<'_>, nodes: &[engine::Node<'_>]) -> PyResult<Vec<Py<PyAny>>> {
    nodes
        .iter()
        .map(|node| match node {
            engine::Node::Markdown(text) => Ok(PyString::new(py, text).into_any().unbind()),
            engine::Node::Block(block) => Ok(Py::new(py, convert(py, block)?)?.into_any()),
        })
        .collect()
}

fn convert(py: Python<'_>, block: &engine::Block<'_>) -> PyResult<Block> {
    let body = match &block.body {
        Some(body) => Some(Py::new(
            py,
            Body {
                source: body.source.to_string(),
                nodes: nodes(py, &body.nodes)?,
            },
        )?),
        None => None,
    };
    let mut values = HashMap::new();
    let attrs = block
        .attrs
        .iter()
        .map(|attr| match attr {
            engine::Attr::Pair { key, value } => {
                // The engine decides which value a repeated key keeps.
                if let Some(kept) = block.get(key) {
                    values.insert((*key).to_string(), kept.to_string());
                }
                ("pair", (*key).to_string(), Some((*value).to_string()))
            }
            engine::Attr::Flag(key) => ("flag", (*key).to_string(), None),
            engine::Attr::Class(name) => ("class", (*name).to_string(), None),
            engine::Attr::Id(name) => ("id", (*name).to_string(), None),
        })
        .collect();
    Ok(Block {
        name: block.name.to_string(),
        line: block.line,
        body,
        attrs,
        values,
        classes: block.classes().into_iter().map(str::to_string).collect(),
        id: block.id().map(str::to_string),
    })
}

/// The engine's error as a Python exception with `kind`, `line` and `column`.
fn syntax_error(py: Python<'_>, error: &engine::Error) -> PyErr {
    let kind = match error.kind {
        engine::ErrorKind::UnclosedTag => "UnclosedTag",
        engine::ErrorKind::StrayClose => "StrayClose",
        engine::ErrorKind::UnclosedBlock { .. } => "UnclosedBlock",
        engine::ErrorKind::NestedBlock { .. } => "NestedBlock",
        engine::ErrorKind::MissingName => "MissingName",
        engine::ErrorKind::UnexpectedCharacter { .. } => "UnexpectedCharacter",
        engine::ErrorKind::MissingValue { .. } => "MissingValue",
        engine::ErrorKind::UnterminatedValue { .. } => "UnterminatedValue",
        // The engine may grow kinds before this glue names them.
        _ => "Unknown",
    };
    let raised = SpellbookSyntaxError::new_err(error.to_string());
    let value = raised.value(py);
    for (name, field) in [("line", error.line), ("column", error.column)] {
        if let Err(failed) = value.setattr(name, field) {
            return failed;
        }
    }
    match value.setattr("kind", kind) {
        Ok(()) => raised,
        Err(failed) => failed,
    }
}

#[pymodule(name = "spellbook_engine")]
fn python_module(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(parse, module)?)?;
    module.add_class::<Block>()?;
    module.add_class::<Body>()?;
    module.add(
        "SpellbookSyntaxError",
        module.py().get_type::<SpellbookSyntaxError>(),
    )
}
