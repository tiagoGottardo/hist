use opencv::{Result, core::*, imgcodecs, imgproc};

fn gray_scale_phase(input_filename: &str) -> Result<()> {
    let src = imgcodecs::imread(input_filename, imgcodecs::IMREAD_GRAYSCALE)?;

    imgcodecs::imwrite(
        &format!("{input_filename}-gray.jpg"),
        &src,
        &opencv::core::Vector::default(),
    )?;

    let mut negative = Mat::default();

    bitwise_not(&src, &mut negative, &no_array())?;

    imgcodecs::imwrite(
        &format!("{input_filename}-gray_negative.jpg"),
        &negative,
        &opencv::core::Vector::default(),
    )?;

    let mut equalized = Mat::default();

    imgproc::equalize_hist(&src, &mut equalized)?;

    imgcodecs::imwrite(
        &format!("{input_filename}-gray_equalized.jpg"),
        &equalized,
        &opencv::core::Vector::default(),
    )?;

    Ok(())
}

fn color_phase(input_filename: &str) -> Result<()> {
    let src = imgcodecs::imread(input_filename, imgcodecs::IMREAD_COLOR)?;
    let mut ycrcb = Mat::default();

    let mut negative = Mat::default();

    bitwise_not(&src, &mut negative, &no_array())?;

    imgcodecs::imwrite(
        &format!("{input_filename}-colorful_negative.jpg"),
        &negative,
        &opencv::core::Vector::default(),
    )?;

    imgproc::cvt_color(
        &src,
        &mut ycrcb,
        imgproc::COLOR_BGR2YCrCb,
        0,
        AlgorithmHint::ALGO_HINT_DEFAULT,
    )?;

    let mut channels = Vector::<Mat>::new();
    split(&ycrcb, &mut channels)?;

    let mut equalized_y = Mat::default();
    imgproc::equalize_hist(&channels.get(0)?, &mut equalized_y)?;
    channels.set(0, equalized_y)?;

    let mut result_ycrcb = Mat::default();
    merge(&channels, &mut result_ycrcb)?;

    let mut final_bgr = Mat::default();
    imgproc::cvt_color(
        &result_ycrcb,
        &mut final_bgr,
        imgproc::COLOR_YCrCb2BGR,
        0,
        AlgorithmHint::ALGO_HINT_DEFAULT,
    )?;

    imgcodecs::imwrite(
        &format!("{input_filename}-colorful_equalized.jpg"),
        &final_bgr,
        &Vector::default(),
    )?;

    Ok(())
}

fn main() -> Result<()> {
    let input_filenames = [
        "a_virgem_das_rochas.jpg",
        "la_nascita_di_venere.jpg",
        "mona_lisa.jpg",
        "resurrection.jpg",
    ];

    for filename in input_filenames.iter() {
        gray_scale_phase(filename)?;
        color_phase(filename)?;
    }

    Ok(())
}
