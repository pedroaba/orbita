#[cfg(target_os = "macos")]
fn main() {
    use objc2::rc::autoreleasepool;
    use objc2_app_kit::NSPasteboard;
    use std::{thread, time::Duration};

    let pasteboard = NSPasteboard::generalPasteboard();
    let mut last_change = pasteboard.changeCount();

    println!("Observando a clipboard. Copie algo para testar.");

    loop {
        autoreleasepool(|_| {
            let current_change = pasteboard.changeCount();

            if current_change == last_change {
                return;
            }

            last_change = current_change;

            println!("Clipboard alterada: geração {current_change}");
        });

        thread::sleep(Duration::from_millis(250));
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Este exemplo usa a clipboard do macOS.");
}
