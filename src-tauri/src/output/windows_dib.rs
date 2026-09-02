//! Windows DIB（设备无关位图）数据构造。
//!
//! 仅在 Windows 平台编译。用于将 `image::RgbImage` 转换为可写入剪贴板的
//! `CF_DIB` 格式字节序列（BITMAPINFOHEADER + 像素数据，行尾 4 字节对齐填充）。

/// 构造 CF_DIB 格式字节序列。
///
/// 修复低优先级 #4：原签名接收 `width: i32, height: i32` 与图像分离，调用方可能
/// 传入与图像实际尺寸不匹配的值，导致越界读或 BITMAPINFOHEADER 与像素数据
/// 不一致。现改为仅接收 `&image::RgbImage`，宽高从图像本身推导，消除不一致风险。
#[cfg(target_os = "windows")]
pub fn create_dib_data(img: &image::RgbImage) -> Vec<u8> {
    let (width_u32, height_u32) = img.dimensions();
    // 图像尺寸由 image crate 保证 >= 0，转为 i32 时需校验不超 i32 正范围
    // （实际图像不会超过 i32::MAX 像素，此处转换安全）
    let width = width_u32 as i32;
    let height = height_u32 as i32;

    let row_size = width * 3;
    let padding = ((4 - (row_size % 4)) % 4) as usize;
    let pixel_data_size = ((row_size + padding as i32) * height) as usize;

    let mut dib_data = Vec::with_capacity(40 + pixel_data_size);

    // BITMAPINFOHEADER（40 字节）
    dib_data.extend_from_slice(&40u32.to_le_bytes());
    dib_data.extend_from_slice(&width.to_le_bytes());
    dib_data.extend_from_slice(&height.to_le_bytes());
    dib_data.extend_from_slice(&1u16.to_le_bytes()); // planes
    dib_data.extend_from_slice(&24u16.to_le_bytes()); // bit count
    dib_data.extend_from_slice(&0u32.to_le_bytes()); // compression
    dib_data.extend_from_slice(&(pixel_data_size as u32).to_le_bytes());
    dib_data.extend_from_slice(&0u32.to_le_bytes()); // x ppm
    dib_data.extend_from_slice(&0u32.to_le_bytes()); // y ppm
    dib_data.extend_from_slice(&0u32.to_le_bytes()); // colors used
    dib_data.extend_from_slice(&0u32.to_le_bytes()); // important colors

    // 像素数据：BGR 顺序，自底向上扫描，每行末尾按 4 字节对齐填充
    for y in (0..height).rev() {
        for x in 0..width {
            let pixel = img.get_pixel(x as u32, y as u32);
            dib_data.push(pixel[2]); // B
            dib_data.push(pixel[1]); // G
            dib_data.push(pixel[0]); // R
        }
        dib_data.extend(vec![0u8; padding]);
    }

    dib_data
}
