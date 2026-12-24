use super::*;

fn table(rows: &[(&str, &str)]) -> Vec<Shortcut> {
    let row = |(trigger, expansion): &(&str, &str)| Shortcut {
        trigger: (*trigger).into(),
        expansion: (*expansion).into(),
    };
    rows.iter().map(row).collect()
}

/// The page as text: headings by their letter, rows by their trigger.
fn read(lines: &[Line], rows: &[Shortcut]) -> Vec<String> {
    lines
        .iter()
        .map(|line| match line {
            Line::Letter(letter) => letter.to_string(),
            Line::Row(index) => rows[*index].trigger.clone(),
        })
        .collect()
}

/// Letters decide before tone marks and case: `đi` sits by `di`, and the plain
/// spelling comes before its marked forms.
#[test]
fn rows_read_in_order_under_their_letters() {
    let rows = table(&[
        ("đi", "đi đâu"),
        ("dz", "dzô"),
        ("Ăn", "ăn cơm"),
        (";ct", "cơm tấm"),
        ("an", "an toàn"),
        ("da", "đã"),
        ("2k", "hai nghìn"),
    ]);
    let book = ShortcutBook::new(&rows);
    assert_eq!(
        read(&book.browse(Shelf::All), &rows),
        ["#", "2k", ";ct", "A", "an", "Ăn", "D", "da", "đi", "dz"]
    );
}

#[test]
fn a_repeat_is_listed_below_the_row_that_fires() {
    let rows = table(&[("ct", "cơm tấm"), ("vn", "Việt Nam"), ("ct", "cà phê")]);
    let book = ShortcutBook::new(&rows);
    let shown = book.browse(Shelf::All);
    assert_eq!(shown[1..3], [Line::Row(0), Line::Row(2)]);
    assert!(book.note(0).is_empty());
    assert!(book.note(2).error.is_some());
    assert_eq!(
        book.browse(Shelf::Flagged),
        [Line::Letter('C'), Line::Row(2)]
    );
}

#[test]
fn passages_have_a_shelf_of_their_own() {
    let forty_one = "a".repeat(41);
    let rows = table(&[
        ("a", "ngắn"),
        ("b", "hai\ndòng"),
        ("c", &forty_one),
        ("d", &forty_one[..40]),
    ]);
    let book = ShortcutBook::new(&rows);
    assert_eq!(read(&book.browse(Shelf::Long), &rows), ["B", "b", "C", "c"]);
    assert_eq!(book.count(Shelf::Long), 2);
    assert_eq!(book.count(Shelf::All), 4);
}

#[test]
fn a_search_ignores_marks_and_lists_the_best_match_first() {
    let rows = table(&[
        ("xct", "xem chi tiết"),
        ("cty", "công ty"),
        ("ty", "tỷ"),
        ("ct", "cơm tấm"),
        ("note", "gọi ct giúp"),
        ("co", "Cảm\nơn"),
    ]);
    let book = ShortcutBook::new(&rows);
    assert_eq!(
        read(&book.search(&fold("CT")), &rows),
        ["ct", "cty", "xct", "note"]
    );
    assert_eq!(read(&book.search(&fold("cảm ơn")), &rows), ["co"]);
    assert!(book.search("khong co").is_empty());
}

/// Following a change row by row ends where reading the table afresh does.
#[test]
fn keeping_up_with_changes_matches_starting_over() {
    let mut rows = table(&[("b", "một"), ("a", "hai"), ("c", "ba")]);
    let mut book = ShortcutBook::new(&rows);
    let same = |book: &ShortcutBook, rows: &[Shortcut]| {
        let fresh = ShortcutBook::new(rows);
        assert_eq!(book.browse(Shelf::All), fresh.browse(Shelf::All));
        assert_eq!(book.search("m"), fresh.search("m"));
        assert_eq!(book.notes, fresh.notes);
    };

    rows.insert(1, table(&[("a", "mới")]).remove(0));
    book.inserted(1, &rows);
    same(&book, &rows);

    rows[0].trigger = "z".into();
    book.replaced(0, &rows);
    same(&book, &rows);

    rows.remove(2);
    book.removed(2, &rows);
    same(&book, &rows);
}
