//! Demo 应用状态：任务模型、筛选逻辑，以及视图回调触发的增删改操作。

use rune::{TextEdit, Tx};

use crate::transfer::{TransferItem, TransferState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Tasks,
    Transfer,
}

impl Page {
    pub fn index(self) -> usize {
        match self {
            Page::Tasks => 0,
            Page::Transfer => 1,
        }
    }

    pub fn from_index(i: usize) -> Self {
        if i == 1 { Page::Transfer } else { Page::Tasks }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    const ALL: [Priority; 3] = [Priority::Low, Priority::Medium, Priority::High];

    pub fn label(self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Priority::Low => 0,
            Priority::Medium => 1,
            Priority::High => 2,
        }
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL[i.min(Self::ALL.len() - 1)]
    }

    pub fn from_label(label: &str) -> Self {
        Self::ALL.iter().copied().find(|p| p.label() == label).unwrap_or(Priority::Medium)
    }
}

#[derive(Clone, Debug)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub note: String,
    pub priority: Priority,
    pub done: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Active,
    Done,
}

impl Filter {
    pub fn index(self) -> usize {
        match self {
            Filter::All => 0,
            Filter::Active => 1,
            Filter::Done => 2,
        }
    }

    pub fn from_index(i: usize) -> Self {
        match i {
            1 => Filter::Active,
            2 => Filter::Done,
            _ => Filter::All,
        }
    }

    fn matches(self, task: &Task) -> bool {
        match self {
            Filter::All => true,
            Filter::Active => !task.done,
            Filter::Done => task.done,
        }
    }
}

/// 底部 Toast 当前展示的提示内容。
pub enum Notice {
    Added(String),
    Completed(String),
    /// 删除时保留原始下标和被删任务，供 Undo 还原。
    Deleted { index: usize, task: Task },
    /// 评审人指派保存后的确认，携带指派人数的数量。
    Assigned(usize),
}

pub struct State {
    pub dark: bool,
    pub page: Page,
    pub tasks: Vec<Task>,
    pub filter: Filter,
    /// 列表工具栏里的搜索框。
    pub search: TextEdit,
    /// 列表底部的快速添加输入框。
    pub new_title: TextEdit,
    /// 「新建任务」对话框里的草稿。
    pub draft_title: TextEdit,
    pub draft_note: TextEdit,
    pub draft_priority: Priority,
    pub dialog_open: bool,
    /// 侧栏「默认优先级」下拉框的选中值与展开状态。
    pub default_priority: Priority,
    pub priority_open: bool,
    pub focus_minutes: f32,
    pub remind: bool,
    pub notice: Option<Notice>,
    /// Transfer 页的候选成员与穿梭框状态。
    pub member_items: Vec<TransferItem>,
    pub members: TransferState,
    next_id: u64,
}

fn member_items() -> Vec<TransferItem> {
    vec![
        TransferItem::new("maya", "Maya Chen", "Product design · Berlin"),
        TransferItem::new("jonas", "Jonas Weber", "Platform · Remote"),
        TransferItem::new("priya", "Priya Nair", "Product · London"),
        TransferItem::new("tomas", "Tomás Silva", "Data · Lisbon"),
        TransferItem::new("aiko", "Aiko Tanaka", "Design systems · Tokyo"),
        TransferItem::new("noah", "Noah Williams", "Mobile · Remote"),
        TransferItem::new("lena", "Lena Fischer", "QA · Berlin").disabled(),
        TransferItem::new("omar", "Omar Haddad", "Security · Remote"),
    ]
}

impl Default for State {
    fn default() -> Self {
        let seed = [
            ("Polish onboarding checklist", "Add keyboard shortcuts to the welcome step", Priority::High, false),
            ("Review pull request #482", "Diff view and inline comments", Priority::Medium, false),
            ("Prepare release notes for v0.4", "Highlight the new table widget", Priority::Medium, false),
            ("Fix scroll restore on resize", "Virtual list jumps after the window narrows", Priority::High, true),
            ("Update design tokens", "Sync radius and elevation scales", Priority::Low, true),
            ("Write headless snapshot tests", "Cover light and dark themes", Priority::Low, false),
        ];
        let tasks = seed
            .iter()
            .enumerate()
            .map(|(i, (title, note, priority, done))| Task {
                id: i as u64 + 1,
                title: (*title).into(),
                note: (*note).into(),
                priority: *priority,
                done: *done,
            })
            .collect();
        Self {
            dark: true,
            page: Page::Tasks,
            tasks,
            filter: Filter::All,
            search: TextEdit::new(""),
            new_title: TextEdit::new(""),
            draft_title: TextEdit::new(""),
            draft_note: TextEdit::new(""),
            draft_priority: Priority::Medium,
            dialog_open: false,
            default_priority: Priority::Medium,
            priority_open: false,
            focus_minutes: 45.0,
            remind: true,
            notice: None,
            member_items: member_items(),
            members: TransferState::new(["maya", "tomas"]),
            next_id: seed.len() as u64 + 1,
        }
    }
}

impl State {
    /// 返回 (已完成数, 总数)。
    pub fn counts(&self) -> (usize, usize) {
        let done = self.tasks.iter().filter(|t| t.done).count();
        (done, self.tasks.len())
    }

    /// 当前筛选 + 搜索命中的任务，保持列表原顺序。
    pub fn visible_tasks(&self) -> Vec<&Task> {
        let query = self.search.text.trim().to_lowercase();
        self.tasks
            .iter()
            .filter(|t| self.filter.matches(t))
            .filter(|t| {
                query.is_empty()
                    || t.title.to_lowercase().contains(&query)
                    || t.note.to_lowercase().contains(&query)
            })
            .collect()
    }

    pub fn toggle(&mut self, id: u64) {
        let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) else { return };
        task.done = !task.done;
        if task.done {
            self.notice = Some(Notice::Completed(task.title.clone()));
        } else if matches!(self.notice, Some(Notice::Completed(_))) {
            self.notice = None;
        }
    }

    pub fn delete(&mut self, id: u64) {
        let Some(index) = self.tasks.iter().position(|t| t.id == id) else { return };
        let task = self.tasks.remove(index);
        self.notice = Some(Notice::Deleted { index, task });
    }

    pub fn undo_delete(&mut self) {
        if let Some(Notice::Deleted { index, task }) = self.notice.take() {
            let at = index.min(self.tasks.len());
            self.tasks.insert(at, task);
        }
    }

    fn push_task(&mut self, title: String, note: String, priority: Priority) {
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.insert(0, Task { id, title: title.clone(), note, priority, done: false });
        // 新任务排在最前面，切回「全部」确保它可见。
        self.filter = Filter::All;
        self.notice = Some(Notice::Added(title));
    }

    /// 列表底部快速添加：只用标题和默认优先级。
    pub fn add_inline(&mut self, tx: &mut Tx) {
        let title = self.new_title.text.trim().to_owned();
        if title.is_empty() {
            return;
        }
        self.push_task(title, String::new(), self.default_priority);
        self.new_title = TextEdit::new("");
        tx.focus("quick-add", true);
    }

    pub fn open_dialog(&mut self, tx: &mut Tx) {
        self.draft_title = TextEdit::new("");
        self.draft_note = TextEdit::new("");
        self.draft_priority = self.default_priority;
        self.dialog_open = true;
        tx.focus("draft-title", true);
    }

    pub fn close_dialog(&mut self) {
        self.dialog_open = false;
    }

    /// 保存评审人指派：只弹提示，实际指派结果已在 `members` 中。
    pub fn save_reviewers(&mut self) {
        let count = self.members.assigned_count(&self.member_items);
        self.notice = Some(Notice::Assigned(count));
    }

    pub fn create_task(&mut self) {
        let title = self.draft_title.text.trim().to_owned();
        if title.is_empty() {
            return;
        }
        let note = self.draft_note.text.trim().to_owned();
        self.push_task(title, note, self.draft_priority);
        self.dialog_open = false;
    }
}
