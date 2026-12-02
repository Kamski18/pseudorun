use winres::WindowsResource;

fn main() {
    let mut res = WindowsResource::new();
    res.set_icon("dist/icon.ico");
    res.compile().unwrap();
}
