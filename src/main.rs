use  std::{fs::{self, read_dir}, io, path::{Path, PathBuf}, thread::self};
use image::{self, DynamicImage, GenericImageView, ImageBuffer, Rgba};
use rand::{rng, seq::SliceRandom};

const MAX_IMAGE_SIZE: u32 = 128;
const OPACITY: f32 = 0.5;

const TEXTURES_PER_THREAD: usize = 100;
struct TexturePack
{
    path: PathBuf,
    overlay_img: ImageBuffer<image::Rgba<u8>, Vec<u8>>,
    resize_factor: f32
}

impl TexturePack
{
    pub fn new(path: PathBuf, reference_texture: &Path, overlay_img: DynamicImage) -> Self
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

        let mut overlay_img = overlay_img.resize(overlay_width, overlay_height, image::imageops::FilterType::Nearest).into_rgba8();
        
        let resize_factor = overlay_width as f32 / width as f32;
        
        for pixel in overlay_img.pixels_mut()
        {
            pixel[3] = (pixel[3] as f32 * OPACITY) as u8;
        }

        TexturePack { path, overlay_img, resize_factor }
    }

    pub fn copy(src: &Path, dst: &Path) -> io::Result<PathBuf>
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
                let _ = fs::copy(entry.path(), dst.join(entry.file_name())).unwrap();
            }
        }

        Ok(dst.to_path_buf())
    }

    pub fn convert(&self)
    {
        // let copy = TexturePack::copy(&self.path,  &std::env::current_dir().unwrap().join("weezer")).unwrap();

        let mut files = TexturePack::walk(&self.path).into_iter().filter(|path| path.to_string_lossy().ends_with(".png")).collect::<Vec<PathBuf>>();
        let _ = files.shuffle(&mut rng());

        let pool = files.chunks(TEXTURES_PER_THREAD).map(|chunk| chunk.to_vec()).collect::<Vec<Vec<PathBuf>>>();
        let mut thread_pool = vec![];

        println!("THREADS: {}", pool.len());

        let mut id = 0;

        for slice in pool
        {
            let overlay_img = self.overlay_img.clone();
            let resize_factor = self.resize_factor;
            let curr_id = id;

            let thread = thread::spawn(move || {
                slice.into_iter().for_each(|path| TexturePack::overlay(resize_factor, &overlay_img, &path).unwrap());
                println!("Thread {curr_id} finished!");
            });

            thread_pool.push(thread);
        
            id += 1;
        }

        for thread in thread_pool
        {
            thread.join().unwrap();
        }
    }

    pub fn overlay(resize_factor: f32, overlay_img: &ImageBuffer<Rgba<u8>, Vec<u8>>, image_path: &Path) -> Result<(), Box<dyn std::error::Error>>
    {
        // println!("Started overlay process!");
        let img: DynamicImage = image::open(&image_path).unwrap();

        let (image_width, image_height) = img.dimensions();

        let fitted = img.resize_exact((image_width as f32 * resize_factor) as u32, (image_height as f32 * resize_factor) as u32, image::imageops::FilterType::Nearest);

        let (image_width, image_height) = fitted.dimensions();

        let (overlay_width, overlay_height) = overlay_img.dimensions();

        let mut altered_img = fitted;

        // println!("Image: ({image_width}, {image_height})");
        // println!("Overlay: ({overlay_width}, {overlay_height})");    
        
        for r in 0..image_height/overlay_height
        {
            for c in 0..image_width/overlay_width
            {
                let _ = image::imageops::overlay(&mut altered_img, overlay_img, (c * overlay_width) as i64, (r * overlay_height) as i64);
            }
        }

        // println!("Finished overlay process!");

        altered_img.save(&image_path).unwrap();

        Ok(())
    }




    pub fn walk(path: &Path) -> Vec<PathBuf>
    {
        let mut res = Vec::new();

        for entry in read_dir(path).unwrap()
        {
            let entry = entry.unwrap();

            res.push(entry.path());

            if entry.file_type().unwrap().is_dir()
            {
                let inner_res = TexturePack::walk(&entry.path().to_path_buf());

                for inner_entry in inner_res
                {
                    res.push(inner_entry);
                }
            }
        }

        res
    }
}

fn main() -> io::Result<()> {

    println!("Started!");
    let dir_path = std::env::current_dir().unwrap().join("DEFAULT_PACK");
    let img_path = std::env::current_dir().unwrap().join("oliver.png");

    println!("Finished reading paths and dirs!");

    let reference = dir_path.join("assets/minecraft/textures/block/beacon.png");

    let image: DynamicImage = image::open(&img_path).unwrap();
    let dir_path = TexturePack::copy(&dir_path, &std::env::current_dir().unwrap().join("weezer")).unwrap();

    println!("Creating texture pack!");

    // let dir_path = dst;



    let texture_pack = TexturePack::new(dir_path, &reference, image);

    // let walk = TexturePack::walk(&buf).into_iter().filter(|path| path.to_string_lossy().ends_with(".png")).collect::<Vec<PathBuf>>();

    // let bar = ProgressBar::new(walk.len() as u64);

    // for entry in walk
    // {
    //     texture_pack.overlay(&entry).unwrap();
    //     bar.inc(1);
    // }

    // bar.finish();

    // let path = std::env::current_dir().unwrap().join("blast_furnace_front_on.png");

    texture_pack.convert();
    // println!("{:?}", walk);

    Ok(())
}
