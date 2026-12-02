// macOS: ikona na pasku menu jest zawsze widoczna (nie ma ukrytych ikon jak przy zegarze Windows),
// więc nie ma czego ustawiać.

pub fn ustaw_w_tle(_widoczna: bool, gotowe: impl FnOnce() + Send + 'static) {
    gotowe();
}
