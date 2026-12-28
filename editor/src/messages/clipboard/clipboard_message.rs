use crate::messages::portfolio::ingest::utility_types::{ApplicationDataItem, ApplicationDataLayer, ApplicationDataVector, DataTransfer};
use crate::messages::prelude::*;
use graph_craft::document::NodeId;

#[impl_message(Message, Clipboard)]
#[derive(PartialEq, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum ClipboardMessage {
	Cut,
	Copy,
	Paste,
	/// Pastes into the focused text field, which only takes the clipboard's text.
	PasteText,
	ReadSelection {
		content: Option<String>,
		cut: bool,
	},
	Write {
		content: DataTransfer,
	},

	CopyLayers,
	CutLayers,
	WriteItems {
		items: Vec<ApplicationDataItem>,
	},
	Rendered {
		id: u64,
		svg: Option<String>,
	},
	Loaded {
		id: u64,
		content: DataTransfer,
	},
	PasteItems {
		items: Vec<ApplicationDataItem>,
	},
	PasteLayers {
		entries: Vec<ApplicationDataLayer>,
	},
	/// Collapses newly pasted layers using the tree paths they actually ended up at, read after `MoveLayersToStack`
	/// has run, since the parent picked beforehand (e.g. an artboard redirect) may not be where a layer lands.
	RestoreCollapsedLayers {
		layers: Vec<NodeId>,
	},
	PasteVectors {
		paths: Vec<ApplicationDataVector>,
	},
}
