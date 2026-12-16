use std::collections::BTreeMap;

use crate::{Layout, Placement, Rect, arrange};

/// Stable identifier assigned by a platform adapter to a native window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowId(pub u64);

/// Workspace identifiers are independent of any operating-system desktop API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkspaceId(pub u32);

/// Client protocol represented by a window in the shared layout engine.
/// X11 clients are supplied by XWayland when running the hybrid compositor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientProtocol {
    Wayland,
    X11,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManagedWindow {
    pub id: WindowId,
    pub workspace: WorkspaceId,
    pub floating: bool,
    pub protocol: ClientProtocol,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub layout: Layout,
    pub gap: i32,
    pub windows: Vec<WindowId>,
    pub focused: Option<WindowId>,
}

impl Workspace {
    fn new(id: WorkspaceId) -> Self {
        Self {
            id,
            layout: Layout::MasterStack,
            gap: 8,
            windows: Vec::new(),
            focused: None,
        }
    }
}

/// Platform-neutral state and policy for a tiling window manager.
///
/// Native backends translate operating-system events into these operations and
/// translate returned placements back into native window geometry requests.
#[derive(Debug, Clone)]
pub struct WindowManager {
    windows: BTreeMap<WindowId, ManagedWindow>,
    workspaces: BTreeMap<WorkspaceId, Workspace>,
}

impl Default for WindowManager {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowManager {
    /// Creates a manager with the first workspace (ID 1).
    pub fn new() -> Self {
        let mut manager = Self {
            windows: BTreeMap::new(),
            workspaces: BTreeMap::new(),
        };
        manager.add_workspace(WorkspaceId(1));
        manager
    }

    pub fn add_workspace(&mut self, id: WorkspaceId) -> bool {
        if self.workspaces.contains_key(&id) {
            return false;
        }
        let _ = self.workspaces.insert(id, Workspace::new(id));
        true
    }

    pub fn remove_workspace(&mut self, id: WorkspaceId) -> bool {
        let Some(workspace) = self.workspaces.get(&id) else {
            return false;
        };
        if !workspace.windows.is_empty() || self.workspaces.len() == 1 {
            return false;
        }
        let _ = self.workspaces.remove(&id);
        true
    }

    /// Registers a native Wayland window. IDs must be unique across backends.
    pub fn add_window(&mut self, id: WindowId, workspace: WorkspaceId) -> bool {
        self.add_window_with_protocol(id, workspace, ClientProtocol::Wayland)
    }

    /// Registers a client from either supported Linux client protocol.
    /// X11 clients enter through the compositor's XWayland integration.
    pub fn add_window_with_protocol(
        &mut self,
        id: WindowId,
        workspace: WorkspaceId,
        protocol: ClientProtocol,
    ) -> bool {
        if self.windows.contains_key(&id) || !self.workspaces.contains_key(&workspace) {
            #[cfg(feature = "debug-logging")]
            tracing::debug!(event = "window_registration_rejected");
            return false;
        }
        let _ = self.windows.insert(
            id,
            ManagedWindow {
                id,
                workspace,
                floating: false,
                protocol,
            },
        );
        if let Some(target) = self.workspaces.get_mut(&workspace) {
            target.windows.push(id);
            target.focused = Some(id);
        }
        #[cfg(feature = "debug-logging")]
        tracing::debug!(event = "window_registered", protocol = ?protocol);
        true
    }

    pub fn remove_window(&mut self, id: WindowId) -> bool {
        let Some(window) = self.windows.remove(&id) else {
            return false;
        };
        if let Some(workspace) = self.workspaces.get_mut(&window.workspace) {
            workspace.windows.retain(|candidate| *candidate != id);
            if workspace.focused == Some(id) {
                workspace.focused = workspace.windows.last().copied();
            }
        }
        #[cfg(feature = "debug-logging")]
        tracing::debug!(event = "window_removed");
        true
    }

    pub fn move_window(&mut self, id: WindowId, destination: WorkspaceId) -> bool {
        if !self.workspaces.contains_key(&destination) {
            return false;
        }
        let Some(window) = self.windows.get_mut(&id) else {
            return false;
        };
        let source = window.workspace;
        if source == destination {
            return true;
        }
        if let Some(workspace) = self.workspaces.get_mut(&source) {
            workspace.windows.retain(|candidate| *candidate != id);
            if workspace.focused == Some(id) {
                workspace.focused = workspace.windows.last().copied();
            }
        }
        window.workspace = destination;
        if let Some(workspace) = self.workspaces.get_mut(&destination) {
            workspace.windows.push(id);
            workspace.focused = Some(id);
        }
        #[cfg(feature = "debug-logging")]
        tracing::debug!(event = "window_moved");
        true
    }

    pub fn set_floating(&mut self, id: WindowId, floating: bool) -> bool {
        let Some(window) = self.windows.get_mut(&id) else {
            return false;
        };
        window.floating = floating;
        true
    }

    pub fn focus_window(&mut self, id: WindowId) -> bool {
        let Some(window) = self.windows.get(&id) else {
            return false;
        };
        if let Some(workspace) = self.workspaces.get_mut(&window.workspace) {
            workspace.focused = Some(id);
            return true;
        }
        false
    }

    pub fn set_layout(&mut self, id: WorkspaceId, layout: Layout) -> bool {
        let Some(workspace) = self.workspaces.get_mut(&id) else {
            return false;
        };
        workspace.layout = layout;
        true
    }

    pub fn set_gap(&mut self, id: WorkspaceId, gap: i32) -> bool {
        let Some(workspace) = self.workspaces.get_mut(&id) else {
            return false;
        };
        workspace.gap = gap.max(0);
        true
    }

    pub fn workspace(&self, id: WorkspaceId) -> Option<&Workspace> {
        self.workspaces.get(&id)
    }

    pub fn window(&self, id: WindowId) -> Option<&ManagedWindow> {
        self.windows.get(&id)
    }

    pub fn workspaces(&self) -> impl Iterator<Item = &Workspace> {
        self.workspaces.values()
    }

    /// Computes tiled placements for one workspace. Floating windows are left
    /// to the backend and are intentionally excluded from the tiling result.
    pub fn arrange_workspace(&self, id: WorkspaceId, area: Rect) -> Vec<Placement> {
        let Some(workspace) = self.workspaces.get(&id) else {
            return Vec::new();
        };
        let tiled: Vec<usize> = workspace
            .windows
            .iter()
            .filter_map(|window_id| {
                self.windows
                    .get(window_id)
                    .filter(|window| !window.floating)
                    .and_then(|window| usize::try_from(window.id.0).ok())
            })
            .collect();
        arrange(&tiled, area, workspace.layout, workspace.gap)
    }
}

/// Contract implemented by each native window-system adapter.
///
/// The shared engine never imports Win32, AppKit, X11, or Wayland APIs.
pub trait PlatformBackend {
    type Error;

    /// Apply geometry to the native windows represented by the placements.
    fn apply_placements(&mut self, placements: &[Placement]) -> Result<(), Self::Error>;

    /// Ask the native window system to focus the given window.
    fn focus_window(&mut self, window: WindowId) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        x: 0,
        y: 0,
        width: 1200,
        height: 800,
    };

    #[test]
    fn wayland_and_x11_clients_share_one_workspace_and_layout_engine() {
        let mut manager = WindowManager::new();
        assert!(manager.add_window_with_protocol(
            WindowId(101),
            WorkspaceId(1),
            ClientProtocol::Wayland,
        ));
        assert!(manager.add_window_with_protocol(
            WindowId(202),
            WorkspaceId(1),
            ClientProtocol::X11,
        ));
        let workspace = manager.workspace(WorkspaceId(1));
        assert_eq!(workspace.map(|item| item.windows.len()), Some(2));
        assert_eq!(
            manager.window(WindowId(101)).map(|item| item.protocol),
            Some(ClientProtocol::Wayland)
        );
        assert_eq!(
            manager.window(WindowId(202)).map(|item| item.protocol),
            Some(ClientProtocol::X11)
        );
        assert_eq!(manager.arrange_workspace(WorkspaceId(1), AREA).len(), 2);
    }

    #[test]
    fn new_manager_starts_with_workspace_one() {
        let manager = WindowManager::new();
        assert!(manager.workspace(WorkspaceId(1)).is_some());
    }

    #[test]
    fn rejects_duplicate_window_ids_and_unknown_workspaces() {
        let mut manager = WindowManager::new();
        assert!(!manager.add_window(WindowId(1), WorkspaceId(99)));
        assert!(manager.add_window(WindowId(1), WorkspaceId(1)));
        assert!(!manager.add_window(WindowId(1), WorkspaceId(1)));
    }

    #[test]
    fn window_lifecycle_updates_workspace_and_focus() {
        let mut manager = WindowManager::new();
        manager.add_window(WindowId(1), WorkspaceId(1));
        manager.add_window(WindowId(2), WorkspaceId(1));
        assert_eq!(
            manager
                .workspace(WorkspaceId(1))
                .map(|workspace| workspace.focused),
            Some(Some(WindowId(2)))
        );
        assert!(manager.remove_window(WindowId(2)));
        assert_eq!(
            manager
                .workspace(WorkspaceId(1))
                .map(|workspace| workspace.focused),
            Some(Some(WindowId(1)))
        );
        assert!(!manager.remove_window(WindowId(2)));
    }

    #[test]
    fn moving_window_updates_both_workspaces() {
        let mut manager = WindowManager::new();
        manager.add_workspace(WorkspaceId(2));
        manager.add_window(WindowId(7), WorkspaceId(1));
        assert!(manager.move_window(WindowId(7), WorkspaceId(2)));
        assert_eq!(
            manager
                .workspace(WorkspaceId(1))
                .map(|workspace| workspace.windows.is_empty()),
            Some(true)
        );
        assert_eq!(
            manager
                .workspace(WorkspaceId(2))
                .map(|workspace| workspace.windows.as_slice()),
            Some(&[WindowId(7)][..])
        );
    }

    #[test]
    fn floating_windows_are_not_tiled() {
        let mut manager = WindowManager::new();
        manager.add_window(WindowId(1), WorkspaceId(1));
        manager.add_window(WindowId(2), WorkspaceId(1));
        manager.set_floating(WindowId(2), true);
        let placements = manager.arrange_workspace(WorkspaceId(1), AREA);
        assert_eq!(placements.len(), 1);
        assert_eq!(placements[0].window, 1);
    }

    #[test]
    fn layout_and_gap_are_configurable_per_workspace() {
        let mut manager = WindowManager::new();
        manager.add_window(WindowId(1), WorkspaceId(1));
        manager.add_window(WindowId(2), WorkspaceId(1));
        manager.set_layout(WorkspaceId(1), Layout::Monocle);
        manager.set_gap(WorkspaceId(1), -20);
        assert_eq!(
            manager
                .workspace(WorkspaceId(1))
                .map(|workspace| (workspace.layout, workspace.gap)),
            Some((Layout::Monocle, 0))
        );
        assert_eq!(manager.arrange_workspace(WorkspaceId(1), AREA).len(), 2);
    }
}
