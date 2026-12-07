use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WindowLayout {
    Tiling,
    Floating,
    Fullscreen,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Window {
    pub id: u32,
    pub title: String,
    pub focused: bool,
}
impl Window {
    pub fn new(id: u32, title: &str) -> Self {
        Self {
            id,
            title: title.to_string(),
            focused: false,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub id: u32,
    pub name: String,
    pub layout: WindowLayout,
    windows: Vec<Window>,
}
impl Workspace {
    pub fn new(id: u32, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            layout: WindowLayout::Tiling,
            windows: Vec::new(),
        }
    }
    pub fn add_window(&mut self, window: Window) {
        self.windows.push(window);
    }
    pub fn remove_window(&mut self, id: u32) {
        self.windows.retain(|w| w.id != id);
    }
    pub fn window_count(&self) -> usize {
        self.windows.len()
    }
    pub fn windows(&self) -> &[Window] {
        &self.windows
    }
    pub fn set_layout(&mut self, layout: WindowLayout) {
        self.layout = layout;
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowManager {
    workspaces: Vec<Workspace>,
    active: u32,
}
impl WindowManager {
    pub fn new() -> Self {
        let mut wm = Self {
            workspaces: Vec::new(),
            active: 1,
        };
        wm.workspaces.push(Workspace::new(1, "Main"));
        wm
    }
    pub fn add_workspace(&mut self, ws: Workspace) {
        self.workspaces.push(ws);
    }
    /// Remove a workspace by id. Fails if it is the active workspace.
    pub fn remove_workspace(&mut self, id: u32) -> Result<(), String> {
        if self.active == id {
            return Err(format!("cannot remove active workspace {id}"));
        }
        let before = self.workspaces.len();
        self.workspaces.retain(|ws| ws.id != id);
        if self.workspaces.len() == before {
            return Err(format!("workspace {id} not found"));
        }
        Ok(())
    }
    pub fn workspace_count(&self) -> usize {
        self.workspaces.len()
    }
    pub fn workspaces(&self) -> &[Workspace] {
        &self.workspaces
    }
    pub fn active_workspace(&self) -> Option<&Workspace> {
        self.workspaces.iter().find(|ws| ws.id == self.active)
    }
    pub fn active_id(&self) -> u32 {
        self.active
    }
    pub fn switch_to(&mut self, id: u32) -> Result<(), String> {
        if self.workspaces.iter().any(|ws| ws.id == id) {
            self.active = id;
            Ok(())
        } else {
            Err(format!("workspace {} not found", id))
        }
    }
    pub fn workspace_mut(&mut self, id: u32) -> Option<&mut Workspace> {
        self.workspaces.iter_mut().find(|ws| ws.id == id)
    }
}
impl Default for WindowManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_window_manager() {
        let wm = WindowManager::new();
        assert_eq!(wm.workspace_count(), 1);
        assert_eq!(wm.active_id(), 1);
    }

    #[test]
    fn test_add_workspace() {
        let mut wm = WindowManager::new();
        let ws = Workspace::new(2, "Secondary");
        wm.add_workspace(ws);
        assert_eq!(wm.workspace_count(), 2);
    }

    #[test]
    fn test_remove_workspace() {
        let mut wm = WindowManager::new();
        let ws = Workspace::new(2, "Secondary");
        wm.add_workspace(ws);
        wm.remove_workspace(2).unwrap();
        assert_eq!(wm.workspace_count(), 1);
    }

    #[test]
    fn test_remove_active_workspace_fails() {
        let mut wm = WindowManager::new();
        assert!(wm.remove_workspace(1).is_err());
    }

    #[test]
    fn test_remove_nonexistent_workspace_fails() {
        let mut wm = WindowManager::new();
        assert!(wm.remove_workspace(99).is_err());
    }

    #[test]
    fn test_switch_workspace() {
        let mut wm = WindowManager::new();
        let ws = Workspace::new(2, "Secondary");
        wm.add_workspace(ws);
        wm.switch_to(2).unwrap();
        assert_eq!(wm.active_id(), 2);
    }

    #[test]
    fn test_switch_nonexistent_workspace_fails() {
        let mut wm = WindowManager::new();
        assert!(wm.switch_to(99).is_err());
    }

    #[test]
    fn test_workspace_windows() {
        let mut wm = WindowManager::new();
        let ws = Workspace::new(2, "Secondary");
        let mut ws_mut = ws;
        ws_mut.add_window(Window::new(1, "Terminal"));
        ws_mut.add_window(Window::new(2, "Browser"));
        wm.add_workspace(ws_mut);
        let ws = wm.workspace_mut(2).unwrap();
        assert_eq!(ws.window_count(), 2);
        assert_eq!(ws.windows()[0].title, "Terminal");
    }

    #[test]
    fn test_window_layout() {
        let mut ws = Workspace::new(1, "Main");
        assert_eq!(ws.layout, WindowLayout::Tiling);
        ws.set_layout(WindowLayout::Floating);
        assert_eq!(ws.layout, WindowLayout::Floating);
    }

    #[test]
    fn test_active_workspace() {
        let wm = WindowManager::new();
        let active = wm.active_workspace().unwrap();
        assert_eq!(active.id, 1);
        assert_eq!(active.name, "Main");
    }
}
