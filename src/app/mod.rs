//! Coordinación general y gestión de estados.

mod dialog;
mod session;

use eframe::egui;

use crate::ui::{self, Action};
use dialog::{Dialog, DialogKind};
pub use session::{Choice, Notice, OpenDocument, Pending, Session};

#[derive(Default)]
pub struct JsonScopeApp {
    session: Session,
    dialog: Option<Dialog>,
    title: String,
}

impl JsonScopeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply_default(&cc.egui_ctx);
        Self::default()
    }

    pub fn session_mut(&mut self) -> &mut Session {
        &mut self.session
    }

    /// Dibuja un fotograma y aplica lo que haya pedido el usuario.
    pub fn render(&mut self, root: &mut egui::Ui) {
        let action = ui::show(root, &mut self.session, self.dialog.is_some());
        if let Some(action) = action {
            self.apply(root.ctx(), action);
            root.ctx().request_repaint();
        }
    }

    fn apply(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::Open => self.show_dialog(ctx, DialogKind::Open),
            Action::SaveAs => self.show_dialog(ctx, DialogKind::SaveAs),
            Action::Save => {
                self.session.save();
            }
            Action::Format => self.session.format(ctx),
            Action::Minify => self.session.minify(ctx),
            Action::Validate => self.session.validate(),
            Action::Resolve(choice) => self.session.resolve(choice),
        }
    }

    fn show_dialog(&mut self, ctx: &egui::Context, kind: DialogKind) {
        if self.dialog.is_none() {
            let current = self.session.open.as_ref().map(|open| open.path.clone());
            self.dialog = Some(Dialog::show(ctx, kind, current));
        }
    }

    fn poll_dialog(&mut self) {
        let Some(result) = self.dialog.as_ref().and_then(Dialog::poll) else {
            return;
        };
        let kind = self.dialog.take().map(|dialog| dialog.kind);
        match (kind, result) {
            (Some(DialogKind::Open), Ok(Some(path))) => self.session.request_load(path),
            (Some(DialogKind::SaveAs), Ok(Some(path))) => {
                self.session.save_as(path);
            }
            (_, Ok(None)) => {} // Cancelado.
            (_, Err(message)) => self.session.notice = Some(Notice::error(message)),
            (None, _) => {}
        }
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let title = self.session.title();
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

impl eframe::App for JsonScopeApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_dialog();

        if ctx.input(|input| input.viewport().close_requested()) && !self.session.may_close() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            // El aviso debe verse aunque la ventana estuviera minimizada.
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if self.session.closing {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.update_title(ctx);
    }

    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.render(root);
    }
}
