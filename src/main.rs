use  std::{io, fs, path::{Path, PathBuf}};
use image::{self, DynamicImage, GenericImageView, ImageBuffer, Rgb, RgbImage};


const MAX_IMAGE_SIZE: u32 = 512;

struct TexturePack
{
    path: PathBuf,
    overlay_img: ImageBuffer<image::Rgba<u8>, Vec<u8>>,
    resize_factor: f32
}

impl TexturePack
{
    pub fn new(path: PathBuf, reference_texture: &Path, mut overlay_img: DynamicImage) -> Self
    {   
        // println!("{:?}", reference_texture);

        
        let ( width, height ) = image::image_dimensions(reference_texture).unwrap();
        let ( overlay_width, overlay_height ) = overlay_img.dimensions();
        
        // println!("Overlay: ({overlay_width}, {overlay_height})");
        
        if overlay_width != overlay_height
        {
            panic!("YOUR IMAGE SUCKS! YOU'RE ACTIVELY RUINING MY LIFE!");
        }
    
        let ( overlay_width, overlay_height ) = ( overlay_width.min(MAX_IMAGE_SIZE), overlay_height.min(MAX_IMAGE_SIZE));

        let mut overlay_img = overlay_img.resize(overlay_width, overlay_height, image::imageops::FilterType::Lanczos3).into_rgba8();
        
        let resize_factor = overlay_width as f32 / width as f32;
        
        for pixel in overlay_img.pixels_mut()
        {
            pixel[3] = (pixel[3] as f32 * 0.2) as u8;
        }

        TexturePack { path, overlay_img, resize_factor }
    }

    pub fn copy(src: &Path, dst: &Path) -> io::Result<()>
    {
        // println!("ROOT: {:?}", src);
        // println!("DSTROOT: {:?}", dst);
        fs::create_dir(&dst)?;


        for entry in fs::read_dir(&src)?
        {

            let entry = entry?;

            if entry.path().is_dir()
            {
                // println!("DIR: {:?}", entry.file_name());
                TexturePack::copy(&entry.path(), &dst.join(entry.file_name())).unwrap();
            }
            else
            {
                // println!("File: {:?}", entry.path());
                fs::copy(entry.path(), dst.join(entry.file_name()));
            }
        }

        Ok(())
    }

    pub fn overlay(&self, image_path: &Path) -> DynamicImage
    {
        println!("Started overlay process!");
        let img: DynamicImage = image::open(&image_path).unwrap();

        let (image_width, image_height) = img.dimensions();

        let fitted = img.resize_exact((image_width as f32 * self.resize_factor) as u32, (image_height as f32 * self.resize_factor) as u32, image::imageops::FilterType::Lanczos3);

        let (image_width, image_height) = fitted.dimensions();

        let (overlay_width, overlay_height) = self.overlay_img.dimensions();

        let mut altered_img = fitted;

        for r in 0..image_height/overlay_height
        {
            for c in 0..image_width/overlay_width
            {
                let _ = image::imageops::overlay(&mut altered_img, &self.overlay_img, (c * image_width) as i64, (r * image_height) as i64);
            }
        }

        println!("Finished overlay process!");

        altered_img
    }
}

fn main() -> io::Result<()> {

    println!("Started!");
    let dir_path = std::env::current_dir().unwrap().join("DEFAULT_PACK");
    let dir = fs::read_dir(&dir_path)?;
    let img_path = std::env::current_dir().unwrap().join("oliver.png");
    println!("Finished reading paths and dirs!");

    let mut image: DynamicImage = image::open(&img_path).unwrap();

    // TexturePack::copy(&dir_path, &std::env::current_dir().unwrap().join("weezer")).unwrap();

    let reference = dir_path.join("assets/minecraft/textures/block/beacon.png");

    println!("Creating texture pack!");
    let texture_pack = TexturePack::new(dir_path, &reference, image);

    texture_pack.overlay(&reference).save("test.png");





    Ok(())
}
