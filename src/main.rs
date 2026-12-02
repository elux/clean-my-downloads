use std::fs;
use std::collections::HashMap;


fn main(){

    let home = std::env::var("USERPROFILE").unwrap();

    let downloads = format!("{}/Downloads", home);
    println!("Cleaning:{}", downloads);


    let files = fs::read_dir(&downloads).unwrap();
    let dry_run = std::env::args().any(|arg| arg == "--dry-run");
    let mut counts: HashMap<&str, usize> = HashMap::new();

    for file in files{
        
        let file = file.unwrap();
        let path = file.path();
        if path.is_file(){
            let ext = path.extension().
            unwrap_or_default().to_str().unwrap_or("").to_lowercase();
            let folder = match ext.as_str(){
                "jpg" | "png" | "jpeg" => "Pictures",
                   "pdf" | "docx" | "txt" => "Documents",
                   "mp3" | "wav" => "Music",
                   "mp4" | "mkv" => "Videos",
                   "zip" | "rar" => "Zips",
                   _ => "Others",
            };

            *counts.entry(folder).or_insert(0) += 1;
            let new_folder = format!("{}/{}", downloads, folder);
            let file_name = path.file_name().unwrap().to_str().unwrap();
            let new_path = format!("{}/{}", new_folder, file_name);
                
            if dry_run{
                println!("[dry-run] Would move {} to {}", file_name, folder);
            } else {
                fs::create_dir_all(&new_folder).unwrap();
              
                fs::rename(&path, &new_path).unwrap();
                println!("Moved {} to {}", file_name, folder);                
            }
        }
    }

    
    let total: usize = counts.values().sum();
    println!("Cleaned {} files:", total);
    for (folder, count) in counts{
        println!("{}: {}", folder, count);
    }
    println!("Cleaning completed!");

}