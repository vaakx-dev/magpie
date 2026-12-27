use super::*;
impl WebView {
    pub fn origin(&self) -> Option<Origin> {
        self.url.as_ref().and_then(Origin::of)
    }

    pub fn prompt(&self) -> Option<&PermissionPrompt> {
        self.prompts.first()
    }

    pub fn asked(&self) -> &BTreeSet<Kind> {
        &self.asked
    }

    fn queued(&self, kind: Kind) -> usize {
        self.prompts
            .iter()
            .filter(|prompt| prompt.kind == kind)
            .count()
    }

    pub(super) fn ask(&mut self, prompt: PermissionPrompt) {
        if prompt.kind == Kind::Popups && self.queued(Kind::Popups) >= MAX_QUEUED_POPUPS {
            return;
        }
        if self.origin().as_ref() == Some(&prompt.origin) {
            self.asked.insert(prompt.kind);
        }
        self.prompts.push(prompt);
    }

    pub(super) fn settle_where(
        &mut self,
        decide: impl Fn(&PermissionPrompt) -> Option<Access>,
        cx: &mut Context<Self>,
    ) {
        for prompt in mem::take(&mut self.prompts) {
            match decide(&prompt) {
                Some(access) => {
                    if let Some(url) = prompt.settle(access) {
                        cx.emit(Event::Opened(url, Disposition::Foreground));
                    }
                }
                None => self.prompts.push(prompt),
            }
        }
    }

    pub(super) fn leave_origin(&mut self, next: &Url) {
        if Origin::of(next) != self.origin() {
            self.asked.clear();
        }
    }

    pub fn answer_once(&mut self, access: Access, cx: &mut Context<Self>) {
        let Some((origin, kind)) = self
            .prompt()
            .map(|first| (first.origin.clone(), first.kind))
        else {
            return;
        };
        let same = move |prompt: &PermissionPrompt| prompt.origin == origin && prompt.kind == kind;
        self.settle_where(|prompt| same(prompt).then_some(access), cx);
        cx.notify();
    }

    pub fn apply_permissions(&mut self, cx: &mut Context<Self>) {
        let runtime = Rc::clone(&self.runtime);
        self.settle_where(
            |prompt| access(runtime.permission(&prompt.origin, prompt.kind)),
            cx,
        );
        cx.notify();
    }

    pub fn clear_site_data(&self) -> Option<impl Future<Output = Result<()>> + use<>> {
        let origin = self.origin()?;
        Some(self.native.as_ref()?.clear_site_data(&origin))
    }
}
