use serde::{Deserialize, Serialize};
use uuid::Uuid;
use rustany_core::{ScanSummary, ScannedFile};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NodeKind {
    File,
    Folder,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    pub id: Uuid,
    pub name: String,
    pub kind: NodeKind,
    pub children: Vec<TreeNode>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderTree {
    pub root: TreeNode,
}

impl FolderTree {
    pub fn from_scan_summary(summary: &ScanSummary) -> Self {
        let mut root = TreeNode {
            id: Uuid::new_v4(),
            name: summary.root_path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            kind: NodeKind::Folder,
            children: Vec::new(),
            metadata: None,
        };

        for file in &summary.files {
            let mut current = &mut root;
            let components: Vec<_> = file.relative_path.components().collect();

            for (i, component) in components.iter().enumerate() {
                let name = component.as_os_str().to_string_lossy().into_owned();
                let is_last = i == components.len() - 1;

                if is_last {
                    current.children.push(TreeNode {
                        id: Uuid::new_v4(),
                        name,
                        kind: NodeKind::File,
                        children: Vec::new(),
                        metadata: None,
                    });
                } else {
                    let folder_idx = current.children.iter().position(|n| n.name == name && matches!(n.kind, NodeKind::Folder));
                    if let Some(idx) = folder_idx {
                        current = &mut current.children[idx];
                    } else {
                        let new_folder = TreeNode {
                            id: Uuid::new_v4(),
                            name,
                            kind: NodeKind::Folder,
                            children: Vec::new(),
                            metadata: None,
                        };
                        current.children.push(new_folder);
                        let len = current.children.len();
                        current = &mut current.children[len - 1];
                    }
                }
            }
        }
        Self { root }
    }

    pub fn to_ascii_tree(&self) -> String {
        let mut out = String::new();
        Self::render_node(&self.root, "", true, &mut out);
        out
    }

    fn render_node(node: &TreeNode, prefix: &str, is_last: bool, out: &mut String) {
        let connector = if is_last { "└── " } else { "├── " };
        out.push_str(&format!("{}{}{}\n", prefix, connector, node.name));
        
        let new_prefix = format!("{}{}", prefix, if is_last { "    " } else { "│   " });
        for (i, child) in node.children.iter().enumerate() {
            let is_last_child = i == node.children.len() - 1;
            Self::render_node(child, &new_prefix, is_last_child, out);
        }
    }
}
