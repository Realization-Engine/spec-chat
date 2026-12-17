use ferroui_view::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("Pass the exported Specification.xaml path")?;
    let document = std::fs::read_to_string(path)?;
    let document = document.replace(
        "https://github.com/wieslawsoltes/ferroui",
        "https://github.com/ferroui",
    );
    ferroui_view::launch(move || window().title("SpecChat architecture")
        .width(1000.0).height(760.0)
        .child(ferroui_view::xaml::xaml(&document)).into_element());
    Ok(())
}
