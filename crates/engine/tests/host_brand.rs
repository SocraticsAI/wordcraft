// Added by Socratics, 2026. See MODIFICATIONS.md.
use wordcraft_engine::{io, Session};

#[test]
fn saved_files_and_author_carry_the_host_name() {
    assert!(wordcraft_doc::brand::set_name("Socratics"));
    let doc = io::open_bytes("blank.docx", &io::save_bytes("blank.docx", &Default::default()).unwrap()).unwrap();
    let s = Session::new(doc);
    assert_eq!(s.author, "Socratics User");
    let docx = io::save_bytes("x.docx", &s.doc).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&docx)).unwrap();
    let mut app = String::new();
    std::io::Read::read_to_string(&mut z.by_name("docProps/app.xml").unwrap(), &mut app).unwrap();
    assert!(app.contains("<Application>Socratics</Application>"), "{app}");
    assert!(!app.contains("WordCraft"), "{app}");
    let pdf = io::save_bytes("x.pdf", &s.doc).unwrap();
    assert!(String::from_utf8_lossy(&pdf).contains("Socratics"));
}
