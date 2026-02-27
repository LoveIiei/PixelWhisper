mod crypto;
mod stego;

slint::include_modules!();

use image::DynamicImage;
use std::cell::RefCell;
use std::rc::Rc;

fn load_image_as_slint(img: &DynamicImage) -> slint::Image {
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width(), rgba.height());
    let buffer =
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(rgba.as_raw(), w, h);
    slint::Image::from_rgba8(buffer)
}

fn main() {
    let app = App::new().unwrap();

    let current_image: Rc<RefCell<Option<DynamicImage>>> = Rc::new(RefCell::new(None));
    let current_path: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    // Load image callback
    {
        let app_weak = app.as_weak();
        let img_ref = current_image.clone();
        let path_ref = current_path.clone();
        app.on_load_image(move || {
            let Some(app) = app_weak.upgrade() else {
                return;
            };
            let file = rfd::FileDialog::new()
                .add_filter("Images", &["png", "jpg", "jpeg"])
                .pick_file();

            if let Some(path) = file {
                let path_str = path.display().to_string();
                match image::open(&path) {
                    Ok(img) => {
                        let slint_img = load_image_as_slint(&img);
                        app.set_preview_image(slint_img);
                        app.set_has_image(true);
                        app.set_image_path(path_str.clone().into());
                        app.set_status_text(
                            format!(
                                "Loaded: {} ({}x{})",
                                path.file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_default(),
                                img.width(),
                                img.height()
                            )
                            .into(),
                        );
                        *img_ref.borrow_mut() = Some(img);
                        *path_ref.borrow_mut() = Some(path_str);
                    }
                    Err(e) => {
                        app.set_status_text(format!("Error loading image: {e}").into());
                    }
                }
            }
        });
    }

    // Encode callback
    {
        let app_weak = app.as_weak();
        let img_ref = current_image.clone();
        app.on_encode_clicked(move || {
            let Some(app) = app_weak.upgrade() else {
                return;
            };

            let img_guard = img_ref.borrow();
            let Some(img) = img_guard.as_ref() else {
                app.set_status_text("No image loaded.".into());
                return;
            };

            let message = app.get_message_text().to_string();
            let password = app.get_password_text().to_string();

            if message.is_empty() {
                app.set_status_text("Enter a message to encode.".into());
                return;
            }
            if password.is_empty() {
                app.set_status_text("Enter a password.".into());
                return;
            }

            app.set_busy(true);
            app.set_status_text("Encrypting and encoding...".into());

            // Encrypt
            let encrypted = match crypto::encrypt(message.as_bytes(), &password) {
                Ok(data) => data,
                Err(e) => {
                    app.set_status_text(format!("Encryption error: {e}").into());
                    app.set_busy(false);
                    return;
                }
            };

            // Embed into image
            let encoded_img = match stego::encode(img, &encrypted) {
                Ok(rgba) => rgba,
                Err(e) => {
                    app.set_status_text(format!("Encoding error: {e}").into());
                    app.set_busy(false);
                    return;
                }
            };

            // Save dialog
            let save_path = rfd::FileDialog::new()
                .add_filter("PNG Image", &["png"])
                .set_file_name("encoded.png")
                .save_file();

            match save_path {
                Some(path) => match encoded_img.save_with_format(&path, image::ImageFormat::Png) {
                    Ok(_) => {
                        app.set_status_text(
                            format!("Encoded and saved to {}", path.display()).into(),
                        );
                    }
                    Err(e) => {
                        app.set_status_text(format!("Save error: {e}").into());
                    }
                },
                None => {
                    app.set_status_text("Save cancelled.".into());
                }
            }
            app.set_busy(false);
        });
    }

    // Decode callback
    {
        let app_weak = app.as_weak();
        let img_ref = current_image.clone();
        app.on_decode_clicked(move || {
            let Some(app) = app_weak.upgrade() else {
                return;
            };

            let img_guard = img_ref.borrow();
            let Some(img) = img_guard.as_ref() else {
                app.set_status_text("No image loaded.".into());
                return;
            };

            let password = app.get_password_text().to_string();
            if password.is_empty() {
                app.set_status_text("Enter the password to decode.".into());
                return;
            }

            app.set_busy(true);
            app.set_status_text("Extracting and decrypting...".into());

            // Extract from LSBs
            let extracted = match stego::decode(img) {
                Ok(data) => data,
                Err(e) => {
                    app.set_status_text(format!("Decode error: {e}").into());
                    app.set_busy(false);
                    return;
                }
            };

            // Decrypt
            match crypto::decrypt(&extracted, &password) {
                Ok(plaintext) => match String::from_utf8(plaintext) {
                    Ok(msg) => {
                        app.set_message_text(msg.into());
                        app.set_status_text("Message decoded successfully!".into());
                    }
                    Err(_) => {
                        app.set_status_text("Decrypted data is not valid UTF-8.".into());
                    }
                },
                Err(e) => {
                    app.set_status_text(format!("Decryption failed: {e}").into());
                }
            }
            app.set_busy(false);
        });
    }

    app.run().unwrap();
}
