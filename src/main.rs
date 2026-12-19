//! Todo Tasks List

use cpui::{App, IconName, Options, Ui};

#[derive(PartialEq, Eq, Copy, Clone, Default)]
enum Filter {
    #[default]
    All,
    Active,
    Done,
}

#[derive(Default)]
struct Todo {
    tasks: Vec<(String, bool)>,
    draft: String,
    filter: Filter,
}

impl App for Todo {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().p(50).gap(20).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.title("Tasks");
                ui.spacer();
                ui.spacer();
                if ui.button("Quit").icon(IconName::LogOut).outline().clicked() {
                    ui.quit();
                }
            });

            ui.spacer();

            let tabs = [
                (Filter::All, "All"),
                (Filter::Active, "Active"),
                (Filter::Done, "Done"),
            ];
            ui.tabs(&mut self.filter, &tabs).line();

            ui.spacer();

            // The clear button shows while there is text.
            if ui
                .text_input(&mut self.draft)
                .self_center()
                .placeholder("Add a task")
                .clearable()
                .submitted()
            {
                if !self.draft.trim().is_empty() {
                    self.tasks.push((self.draft.trim().to_owned(), false));
                    self.draft.clear();
                }
            };

            ui.spacer();
            ui.spacer();

            let mut remove_task: Option<usize> = None;

            self.tasks
                .iter_mut()
                .enumerate()
                .for_each(|(i, (task, done))| {
                    if (self.filter == Filter::Active && !*done)
                        || (self.filter == Filter::Done && *done)
                        || (self.filter == Filter::All)
                    {
                        ui.row().w_fill().gap(8).children(|ui| {
                            ui.checkbox(done, &task);
                            ui.spacer();
                            if ui
                                .button("Delete")
                                .icon(IconName::Close)
                                .icon_only()
                                .tooltip("Delete")
                                .small()
                                .ghost()
                                .clicked()
                            {
                                remove_task = Some(i);
                            }
                        });
                    }
                });

            if let Some(index) = remove_task {
                self.tasks.remove(index);
            }
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(
        Options::new("Tasks").size(480, 520).transparent(true),
        Todo::default(),
    )
}
