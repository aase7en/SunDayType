//! SunDayType Windows selected-input-source research, synthetic only.
//! No TSF registration, global hook, SendInput, clipboard, network or storage.
//! The host must own the composition and revalidate the exact snapshot before
//! an edit. This reducer does not access or mutate a real application.
use sundaytype::{convert, Direction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout { English, Thai }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field { PilotPlainText, Password, Code, Unknown }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Off, Suggest, Auto }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    pub id: u64,
    pub generation: u64,
    pub selected_source: bool,
    pub pilot_editor: bool,
    pub field: Field,
}
impl Session {
    fn admitted(self) -> bool {
        self.id != 0 && self.generation != 0 && self.selected_source
            && self.pilot_editor && self.field == Field::PilotPlainText
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub session: Session,
    pub revision: u64,
    /// UTF-16 offset and length within the host's document.
    pub caret: u32,
    pub selection_length: u32,
    pub marked: Option<(u32, u32)>,
}
impl Snapshot {
    fn matches(self, anchor: u32, known: u32) -> bool {
        if !self.session.admitted() || self.selection_length != 0 { return false; }
        if known == 0 {
            self.marked.is_none() && self.caret == anchor
        } else {
            self.marked == Some((anchor, known))
                && anchor.checked_add(known) == Some(self.caret)
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Key(char), Backspace, Space, AcceptPrediction(String), Cancel, ExternalChange,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Replace only this input source's marked composition.
    SetMarked { anchor: u32, previous_utf16: u32, text: String },
    /// Commit only this source's composition; do not rewrite surrounding text.
    Commit { anchor: u32, previous_utf16: u32, text: String, next_layout: Layout },
    /// Caller can pass event through; if it held a mark, host must end its own
    /// mark normally without rewriting it. No correction or layout switch.
    PassThrough,
    /// Abandon pending state without issuing any host text replacement.
    Abandon,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    expected: Snapshot,
    edit: Edit,
    expected_candidate: Option<String>,
    next_token: String,
    next_layout: Layout,
    /// Explicit prediction acceptance must match the proposal's own candidate.
    next_candidate: Option<String>,
}
impl Proposal {
    pub fn expected(&self) -> Snapshot { self.expected }
    pub fn edit(&self) -> &Edit { &self.edit }
}
pub const MAX_TOKEN_SCALARS: usize = 24;
fn utf16_len(s: &str) -> u32 { s.encode_utf16().count() as u32 }
fn key_reading(key: char, layout: Layout) -> String {
    match layout {
        Layout::English => key.to_string(),
        Layout::Thai => convert(&key.to_string(), Direction::EnglishToThai),
    }
}
fn printable(key: char) -> bool { key.is_ascii() && !key.is_ascii_control() && !key.is_ascii_whitespace() }
fn corrected(token: &str, current: Layout) -> Option<(String, Layout)> {
    let suggested = sundaytype::suggest(token);
    if suggested == token { return None; }
    let expected = match current {
        Layout::English => convert(token, Direction::EnglishToThai),
        Layout::Thai => convert(token, Direction::ThaiToEnglish),
    };
    if suggested != expected { return None; }
    Some((suggested, match current { Layout::English => Layout::Thai, Layout::Thai => Layout::English }))
}

pub struct Pilot {
    session: Option<Session>,
    layout: Layout,
    mode: Mode,
    anchor: u32,
    revision: u64,
    token: String,
    candidate: Option<String>,
}

impl Pilot {
    pub fn new(layout: Layout, mode: Mode) -> Self {
        Self { session: None, layout, mode, anchor: 0, revision: 0, token: String::new(), candidate: None }
    }
    pub fn layout(&self) -> Layout { self.layout }
    pub fn has_token(&self) -> bool { !self.token.is_empty() }
    pub fn deactivate(&mut self) {
        self.session = None;
        self.token.clear();
        self.candidate = None;
    }
    pub fn activate(&mut self, s: Snapshot) -> bool {
        self.deactivate();
        if self.mode == Mode::Off || !s.matches(s.caret, 0) { return false; }
        self.session = Some(s.session);
        self.anchor = s.caret;
        self.revision = s.revision;
        true
    }
    fn valid(&self, s: Snapshot) -> bool {
        self.session == Some(s.session) && self.revision == s.revision
            && self.mode != Mode::Off && s.matches(self.anchor, utf16_len(&self.token))
    }
    fn plan(&self, s: Snapshot, edit: Edit, token: String, layout: Layout, candidate: Option<String>) -> Proposal {
        Proposal { expected: s, edit, expected_candidate: self.candidate.clone(), next_token: token, next_layout: layout, next_candidate: candidate }
    }
    /// Candidate comes from the separately developed offline shared prediction
    /// engine. The hypothetical adapter makes no guesses itself. Set only in an
    /// admitted exact composition; do not record contextual text.
    pub fn offer_prediction(&mut self, s: Snapshot, candidate: &str) -> bool {
        self.candidate = None;
        if !self.valid(s) || self.token.is_empty() { return false; }
        let n = candidate.chars().count();
        if !(1..=MAX_TOKEN_SCALARS).contains(&n) || candidate == self.token
            || !candidate.starts_with(&self.token)
            || candidate.chars().any(|c| c.is_control() || c.is_whitespace()
                || c.is_ascii_digit() || matches!(c, '@' | '#' | '$' | '=' | ':' | '_' | '\\' | '/')) {
            return false;
        }
        self.candidate = Some(candidate.to_owned());
        true
    }

    /// Requires one current, verified snapshot; no typing data is retained from
    /// denied fields. Proposals are inert until the host confirms exact apply.
    pub fn prepare(&mut self, s: Snapshot, event: Event) -> Proposal {
        if !self.valid(s) || matches!(event, Event::Cancel | Event::ExternalChange) {
            self.deactivate();
            return self.plan(s, Edit::Abandon, String::new(), self.layout, None);
        }
        let old = utf16_len(&self.token);
        let mark = |text: String| Edit::SetMarked { anchor: self.anchor, previous_utf16: old, text };
        match event {
            Event::Key(ch) if printable(ch) && self.token.chars().count() < MAX_TOKEN_SCALARS => {
                let mut token = self.token.clone();
                token.push_str(&key_reading(ch, self.layout));
                self.plan(s, mark(token.clone()), token, self.layout, None)
            }
            Event::Backspace if !self.token.is_empty() => {
                let mut token = self.token.clone();
                token.pop();
                self.plan(s, mark(token.clone()), token, self.layout, None)
            }
            Event::Space if !self.token.is_empty() => {
                let (word, next_layout) = if self.mode == Mode::Auto {
                    corrected(&self.token, self.layout).unwrap_or((self.token.clone(), self.layout))
                } else { (self.token.clone(), self.layout) };
                self.plan(s, Edit::Commit { anchor: self.anchor, previous_utf16: old,
                    text: format!("{word} "), next_layout }, String::new(), next_layout, None)
            }
            Event::AcceptPrediction(word) if self.candidate.as_deref() == Some(word.as_str()) => {
                self.plan(s, Edit::Commit { anchor: self.anchor, previous_utf16: old,
                    text: word, next_layout: self.layout }, String::new(), self.layout, None)
            }
            _ => {
                self.deactivate();
                self.plan(s, Edit::PassThrough, String::new(), self.layout, None)
            }
        }
    }
    /// First gate immediately before a hypothetical edit session applies plan.
    /// If document state changed, abandon instead of trying to find/rewrite text.
    pub fn may_apply(&self, plan: &Proposal, observed: Snapshot) -> bool {
        observed == plan.expected && self.valid(observed) && self.candidate == plan.expected_candidate
            && match &plan.edit { Edit::SetMarked { .. } | Edit::Commit { .. } => true, _ => false }
    }
    /// Update local input reading only after verified host acknowledgement.
    /// The host must have applied the exact plan and verified owned ranges; a
    /// denied/unknown result abandons state and never switches language.
    pub fn confirm_applied(&mut self, p: Proposal, before: Snapshot, after: Snapshot, applied: bool) -> bool {
        if !applied || !self.may_apply(&p, before)
            || after.session != before.session
            || before.revision.checked_add(1) != Some(after.revision) {
            self.deactivate();
            return false;
        }
        let valid_after = match &p.edit {
            Edit::SetMarked { .. } => after.matches(self.anchor, utf16_len(&p.next_token)),
            Edit::Commit { text, .. } => self.anchor.checked_add(utf16_len(text))
                .is_some_and(|new_anchor| after.matches(new_anchor, 0)),
            _ => false,
        };
        if !valid_after {
            self.deactivate();
            return false;
        }
        if matches!(p.edit, Edit::Commit{..}) { self.anchor = after.caret; }
        self.token = p.next_token;
        self.candidate = p.next_candidate;
        self.layout = p.next_layout;
        self.revision = after.revision;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> Snapshot {
        Snapshot { session: Session { id: 1, generation: 1, selected_source: true, pilot_editor: true,
            field: Field::PilotPlainText }, revision: 0, caret: 10, selection_length: 0, marked: None }
    }
    fn ack(p: &mut Pilot, plan: Proposal, s: Snapshot) -> Snapshot {
        assert!(p.may_apply(&plan, s));
        let mut out = s;
        out.revision += 1;
        match &plan.edit {
            Edit::SetMarked { anchor, text, .. } => {
                let n = utf16_len(text);
                out.marked = (n != 0).then_some((*anchor, n));
                out.caret = *anchor + n;
            }
            Edit::Commit { anchor, text, .. } => {
                out.marked = None;
                out.caret = *anchor + utf16_len(text);
            }
            _ => panic!("not an edit"),
        }
        assert!(p.confirm_applied(plan, s, out, true));
        out
    }
    fn type_keys(p: &mut Pilot, mut s: Snapshot, keys: &str) -> Snapshot {
        for c in keys.chars() {
            let plan = p.prepare(s, Event::Key(c));
            s = ack(p, plan, s);
        }
        s
    }
    fn pilot(layout: Layout, mode: Mode) -> (Pilot, Snapshot) {
        let s=base(); let mut p=Pilot::new(layout, mode); assert!(p.activate(s)); (p,s)
    }
    #[test] fn actually_wrong_en_to_th_then_next_key_thai() {
        let (mut p,s) = pilot(Layout::English,Mode::Auto);
        let s=type_keys(&mut p,s,"l;ylfu");
        let plan=p.prepare(s,Event::Space);
        assert_eq!(plan.edit,Edit::Commit{anchor:10,previous_utf16:6,text:"สวัสดี ".into(),next_layout:Layout::Thai});
        assert_eq!(p.layout(),Layout::English);
        let s=ack(&mut p,plan,s);
        assert_eq!(p.layout(),Layout::Thai);
        assert!(matches!(p.prepare(s,Event::Key('l')).edit,Edit::SetMarked{text,..} if text=="ส"));
    }
    #[test] fn actually_wrong_th_to_en_then_next_key_en() {
        let (mut p,s)=pilot(Layout::Thai,Mode::Auto);
        let s=type_keys(&mut p,s,"correct");
        let plan=p.prepare(s,Event::Space);
        assert!(matches!(&plan.edit,Edit::Commit{text,next_layout:Layout::English,..} if text=="correct "));
        let s=ack(&mut p,plan,s);
        assert_eq!(p.layout(),Layout::English);
        assert!(matches!(p.prepare(s,Event::Key('a')).edit,Edit::SetMarked{text,..} if text=="a"));
    }
    #[test] fn known_english_untouched() {
        let (mut p,s)=pilot(Layout::English,Mode::Auto);
        let s=type_keys(&mut p,s,"hello");
        assert!(matches!(p.prepare(s,Event::Space).edit,Edit::Commit{text,next_layout:Layout::English,..} if text=="hello "));
    }
    #[test] fn unknown_token_preserved() {
        let (mut p,s)=pilot(Layout::English,Mode::Auto);
        let s=type_keys(&mut p,s,"zzzzqqqq");
        assert!(matches!(p.prepare(s,Event::Space).edit,Edit::Commit{text,next_layout:Layout::English,..} if text=="zzzzqqqq "));
    }
    #[test] fn suggest_mode_never_autoswitches() {
        let (mut p,s)=pilot(Layout::English,Mode::Suggest);
        let s=type_keys(&mut p,s,"l;ylfu");
        assert!(matches!(p.prepare(s,Event::Space).edit,Edit::Commit{text,next_layout:Layout::English,..} if text=="l;ylfu "));
    }
    #[test] fn prediction_requires_explicit_matching_acceptance() {
        let (mut p,s)=pilot(Layout::English,Mode::Suggest);
        let s=type_keys(&mut p,s,"hel");
        assert!(p.offer_prediction(s,"hello"));
        let plan=p.prepare(s,Event::AcceptPrediction("hello".into()));
        assert!(matches!(&plan.edit,Edit::Commit{text,..} if text=="hello"));
        assert_eq!(p.layout(),Layout::English);
        ack(&mut p,plan,s);
    }
    #[test] fn unoffered_prediction_not_inserted() {
        let (mut p,s)=pilot(Layout::English,Mode::Suggest);
        let s=type_keys(&mut p,s,"hel");
        assert!(p.offer_prediction(s,"hello"));
        assert_eq!(p.prepare(s,Event::AcceptPrediction("help".into())).edit,Edit::PassThrough);
        assert!(!p.has_token());
    }
    #[test] fn changed_prediction_invalidates_pending_acceptance() {
        let (mut p,s)=pilot(Layout::English,Mode::Suggest);
        let s=type_keys(&mut p,s,"hel");
        assert!(p.offer_prediction(s,"hello"));
        let plan=p.prepare(s,Event::AcceptPrediction("hello".into()));
        assert!(p.offer_prediction(s,"help"));
        assert!(!p.may_apply(&plan,s));
    }
    #[test] fn invalid_prediction_shapes_denied() {
        let (mut p,s)=pilot(Layout::English,Mode::Suggest);
        let s=type_keys(&mut p,s,"hel");
        for bad in ["hello world","hello@","hello123","help:","help_","bye"] {
            assert!(!p.offer_prediction(s,bad));
        }
    }
    #[test] fn all_non_pilot_fields_rejected_before_activation() {
        for field in [Field::Password,Field::Code,Field::Unknown] {
            let mut p=Pilot::new(Layout::English,Mode::Auto);
            let mut s=base(); s.session.field=field;
            assert!(!p.activate(s));
            assert_eq!(p.prepare(s,Event::Key('x')).edit,Edit::Abandon);
            assert!(!p.has_token());
        }
    }
    #[test] fn selected_source_and_editor_both_required() {
        for (source,editor) in [(false,true),(true,false),(false,false)] {
            let mut p=Pilot::new(Layout::English,Mode::Auto);
            let mut s=base(); s.session.selected_source=source; s.session.pilot_editor=editor;
            assert!(!p.activate(s));
        }
    }
    #[test] fn opt_out_mode_denies() {
        let mut p=Pilot::new(Layout::English,Mode::Off); assert!(!p.activate(base()));
    }
    #[test] fn focus_loss_and_stale_plan_never_switch() {
        let (mut p,s)=pilot(Layout::English,Mode::Auto);
        let s=type_keys(&mut p,s,"l;ylfu"); let proposal=p.prepare(s,Event::Space);
        let mut stale=s; stale.session.generation+=1;
        assert!(!p.may_apply(&proposal,stale));
        assert!(!p.confirm_applied(proposal,stale,stale,true));
        assert_eq!(p.layout(),Layout::English); assert!(!p.has_token());
    }
    #[test] fn failed_host_edit_no_switch() {
        let (mut p,s)=pilot(Layout::English,Mode::Auto);
        let s=type_keys(&mut p,s,"l;ylfu"); let proposal=p.prepare(s,Event::Space);
        assert!(!p.confirm_applied(proposal,s,s,false));
        assert_eq!(p.layout(),Layout::English); assert!(!p.has_token());
    }
    #[test] fn wrong_after_ack_rejected() {
        let (mut p,s)=pilot(Layout::English,Mode::Auto);
        let plan=p.prepare(s,Event::Key('a')); let mut after=s; after.revision+=1;
        assert!(!p.confirm_applied(plan,s,after,true));
        assert!(!p.has_token());
    }
    #[test] fn selection_or_unknown_mark_abandons() {
        let (mut p,s)=pilot(Layout::English,Mode::Auto);
        let s=type_keys(&mut p,s,"h"); let mut changed=s; changed.selection_length=1;
        assert_eq!(p.prepare(changed,Event::Key('i')).edit,Edit::Abandon);
        assert!(!p.has_token());
    }
    #[test] fn changed_revision_abandons() {
        let (mut p,mut s)=pilot(Layout::English,Mode::Auto); s.revision+=1;
        assert_eq!(p.prepare(s,Event::Key('h')).edit,Edit::Abandon);
    }
    #[test] fn external_change_clears_state() {
        let (mut p,s)=pilot(Layout::English,Mode::Auto); let s=type_keys(&mut p,s,"abc");
        assert_eq!(p.prepare(s,Event::ExternalChange).edit,Edit::Abandon);
        assert!(!p.has_token());
    }
    #[test] fn overflow_abandons_without_rewrite() {
        let (mut p,s)=pilot(Layout::English,Mode::Auto);
        let s=type_keys(&mut p,s,&"a".repeat(MAX_TOKEN_SCALARS));
        assert_eq!(p.prepare(s,Event::Key('a')).edit,Edit::PassThrough);
        assert!(!p.has_token());
    }
    #[test] fn backspace_updates_owned_range_only() {
        let (mut p,s)=pilot(Layout::Thai,Mode::Auto);
        let s=type_keys(&mut p,s,"l;");
        let plan=p.prepare(s,Event::Backspace);
        assert!(matches!(&plan.edit,Edit::SetMarked{anchor:10,previous_utf16:2,text} if text=="ส"));
        let s=ack(&mut p,plan,s);
        let plan=p.prepare(s,Event::Backspace);
        let s=ack(&mut p,plan,s);
        assert_eq!(s.marked,None); assert_eq!(s.caret,10);
    }
    #[test] fn utf16_counts_non_bmp_correctly() { assert_eq!(utf16_len("ก😀"),3); }
    #[test] fn control_and_non_ascii_events_pass_through() {
        for ch in ['\t','\n','😀'] {
            let (mut p,s)=pilot(Layout::English,Mode::Auto);
            assert_eq!(p.prepare(s,Event::Key(ch)).edit,Edit::PassThrough);
        }
    }
    #[test] fn secret_shaped_tokens_preserved() {
        let (mut p,s)=pilot(Layout::English,Mode::Auto);
        let s=type_keys(&mut p,s,"token_123");
        assert!(matches!(p.prepare(s,Event::Space).edit,Edit::Commit{text,next_layout:Layout::English,..} if text=="token_123 "));
    }
}
