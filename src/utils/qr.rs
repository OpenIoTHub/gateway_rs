use anyhow::Result;
use qrcode::QrCode;

pub const STD_HOST: &str = "guonei.servers.iothub.cloud";

const GATEWAY_QR_BY_ID_TEMPLATE: &str = "https://iothub.cloud/a/g?id=";
const GATEWAY_QR_BY_ID_AND_HOST_TEMPLATE: &str = "https://iothub.cloud/a/g?id=";

fn qr_url(id: &str, host: &str) -> String {
    if host.is_empty() || host == STD_HOST {
        format!("{}{}", GATEWAY_QR_BY_ID_TEMPLATE, id)
    } else {
        format!("{}{}&host={}", GATEWAY_QR_BY_ID_AND_HOST_TEMPLATE, id, host)
    }
}

pub fn display_qr_code_by_id(id: &str, host: &str) -> Result<()> {
    let content = qr_url(id, host);
    let code = QrCode::new(content.as_bytes())?;
    let string = code
        .render::<char>()
        .quiet_zone(false)
        .module_dimensions(2, 1)
        .build();

    println!("Use OpenIoTHub to scan the following QR code and add a gateway({})", id);
    println!("{}", string);
    println!("If the above QR code cannot be scanned, please open the following link and scan the QR code in page:");
    if host.is_empty() || host == STD_HOST {
        println!(
            "https://api.iot-manager.iothub.cloud/v1/displayGatewayQRCodeById?id={}",
            id
        );
    } else {
        println!(
            "https://api.iot-manager.iothub.cloud/v1/displayGatewayQRCodeById?id={}&host={}",
            id, host
        );
    }
    Ok(())
}

pub fn get_qr_png_by_id(id: &str) -> Result<Vec<u8>> {
    let content = format!("{}{}", GATEWAY_QR_BY_ID_TEMPLATE, id);
    qr_to_png(&content)
}

pub fn get_qr_png_by_id_and_host(id: &str, host: &str) -> Result<Vec<u8>> {
    let content = format!("{}{}&host={}", GATEWAY_QR_BY_ID_AND_HOST_TEMPLATE, id, host);
    qr_to_png(&content)
}

fn qr_to_png(content: &str) -> Result<Vec<u8>> {
    let code = QrCode::new(content.as_bytes())?;
    let image = code.render::<image::Luma<u8>>().build();

    let width = image.width();
    let height = image.height();

    // Scale up to 300x300
    let scale = std::cmp::max(1, 300 / std::cmp::max(width, height));
    let new_width = width * scale;
    let new_height = height * scale;

    let mut scaled = image::GrayImage::new(new_width, new_height);
    for y in 0..new_height {
        for x in 0..new_width {
            let src_x = x / scale;
            let src_y = y / scale;
            scaled.put_pixel(x, y, *image.get_pixel(src_x, src_y));
        }
    }

    let mut png_data = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png_data);
    use image::ImageEncoder;
    encoder.write_image(
        &scaled,
        new_width,
        new_height,
        image::ExtendedColorType::L8,
    )?;
    Ok(png_data)
}
