//! Atomic, immutable storage for verified translation model generations.
//! The caller must authenticate upstream metadata before installation. Local
//! hashes detect corruption; they do not establish publisher authenticity.
use std::{fs::{self,File,OpenOptions},io::{Read,Write},path::{Path,PathBuf},sync::atomic::{AtomicU64,Ordering}};
use serde::{Deserialize,Serialize};
use sha2::{Digest,Sha256};

const MAX_FILE:u64=128*1024*1024;
const MAX_TOTAL:u64=256*1024*1024;
static SEQ:AtomicU64=AtomicU64::new(0);

#[derive(Clone,Debug)]
pub struct ModelFileInput<'a>{pub name:&'a str,pub bytes:&'a [u8],pub expected_sha256:&'a str}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Pointer{schema:u32,set_id:String}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest{schema:u32,source:String,target:String,set_id:String,files:Vec<Record>}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Record{name:String,size:u64,sha256:String}

pub fn install_model_set(root:&Path,source:&str,target:&str,files:&[ModelFileInput<'_>])->Result<String,String>{
    language(source)?;language(target)?;
    if source==target{return Err("La pareja de idiomas no puede ser idéntica".into())}
    validate_inputs(files)?;
    let mut records=Vec::new();let mut total=0u64;
    for f in files{
        let n=f.bytes.len() as u64;
        if n==0||n>MAX_FILE{return Err(format!("Tamaño no permitido: {}",f.name))}
        total=total.checked_add(n).ok_or("Tamaño total desbordado")?;
        if total>MAX_TOTAL{return Err("El conjunto supera el límite total".into())}
        let expected=decode(f.expected_sha256)?;
        if Sha256::digest(f.bytes).as_slice()!=expected.as_slice(){return Err(format!("SHA-256 incorrecto: {}",f.name))}
        records.push(Record{name:f.name.into(),size:n,sha256:f.expected_sha256.to_ascii_lowercase()});
    }
    records.sort_by(|a,b|a.name.cmp(&b.name));
    let identity=serde_json::to_vec(&(source,target,&records)).map_err(|e|e.to_string())?;
    let set_id=hex(&Sha256::digest(identity));
    let manifest=Manifest{schema:1,source:source.into(),target:target.into(),set_id:set_id.clone(),files:records};
    ensure_dir(root)?;
    let pair=root.join(pair_key(source,target));ensure_child(root,&pair)?;
    let sets=pair.join("sets");ensure_child(&pair,&sets)?;
    let final_dir=sets.join(&set_id);
    if final_dir.exists(){verify_generation(&final_dir,&manifest)?;}else{
        let staging=create_staging(&sets)?;
        if let Err(e)=write_generation(&staging,&manifest,files){let _=fs::remove_dir_all(&staging);return Err(e)}
        fs::rename(&staging,&final_dir).map_err(|e|format!("No se pudo publicar generación: {e}"))?;
        sync_dir(&sets)?;
    }
    let pointer=serde_json::to_vec(&Pointer{schema:1,set_id:set_id.clone()}).map_err(|e|e.to_string())?;
    atomic_replace(&pair,"active.json",&pointer)?;
    Ok(set_id)
}

pub fn resolve_active_file(root:&Path,relative:&str)->Option<PathBuf>{
    if !real_dir(root){return None}
    let mut p=Path::new(relative).components();
    let pair=p.next()?.as_os_str().to_str()?;let name=p.next()?.as_os_str().to_str()?;
    if p.next().is_some()||!valid_pair(pair)||!valid_name(name){return None}
    let base=root.join(pair);if !real_dir(&base){return None}
    let pointer_path=base.join("active.json");if !regular(&pointer_path){return None}
    let bytes=fs::read(pointer_path).ok()?;if bytes.len()>4096{return None}
    let pointer:Pointer=serde_json::from_slice(&bytes).ok()?;
    if pointer.schema!=1||!valid_id(&pointer.set_id){return None}
    let sets=base.join("sets");let generation=sets.join(&pointer.set_id);
    if !real_dir(&sets)||!real_dir(&generation){return None}
    let mp=generation.join("manifest.json");if !regular(&mp){return None}
    let mb=fs::read(mp).ok()?;if mb.len()>65536{return None}
    let m:Manifest=serde_json::from_slice(&mb).ok()?;
    if !validate_manifest(&m,pair,&pointer.set_id){return None}
    let r=m.files.iter().find(|r|r.name==name)?;
    if !valid_name(&r.name)||r.size==0||r.size>MAX_FILE{return None}
    let file=generation.join(name);if !regular(&file){return None}
    if fs::metadata(&file).ok()?.len()!=r.size{return None}
    if !file_hash_matches(&file,&r.sha256).ok()?{return None}
    Some(file)
}

fn validate_inputs(files:&[ModelFileInput<'_>])->Result<(),String>{
    if !(3..=6).contains(&files.len()){return Err("El conjunto debe tener entre 3 y 6 archivos".into())}
    let mut names=std::collections::BTreeSet::new();
    for f in files{if !valid_name(f.name)||!names.insert(f.name){return Err("Nombre duplicado o no permitido".into())}decode(f.expected_sha256)?;}
    if !names.contains("model")||!names.contains("lex")||!(names.contains("vocab")||(names.contains("srcvocab")&&names.contains("trgvocab"))){return Err("Faltan archivos obligatorios del modelo".into())}
    if names.contains("vocab")&&(names.contains("srcvocab")||names.contains("trgvocab"))||names.contains("srcvocab")!=names.contains("trgvocab"){return Err("Formato de vocabulario mezclado o incompleto".into())}
    Ok(())
}
fn write_generation(dir:&Path,m:&Manifest,files:&[ModelFileInput<'_>])->Result<(),String>{
    for f in files{let mut out=new_private_file(&dir.join(f.name))?;out.write_all(f.bytes).map_err(|e|e.to_string())?;out.sync_all().map_err(|e|e.to_string())?;}
    let bytes=serde_json::to_vec(m).map_err(|e|e.to_string())?;let mut out=new_private_file(&dir.join("manifest.json"))?;out.write_all(&bytes).map_err(|e|e.to_string())?;out.sync_all().map_err(|e|e.to_string())?;sync_dir(dir)?;verify_generation(dir,m)
}
fn validate_manifest(m:&Manifest,pair:&str,set_id:&str)->bool{
    if m.schema!=1||m.set_id!=set_id||!valid_id(set_id)
        ||language(&m.source).is_err()||language(&m.target).is_err()
        ||m.source==m.target||pair_key(&m.source,&m.target)!=pair
        ||!(3..=6).contains(&m.files.len()){return false}
    let mut names=std::collections::BTreeSet::new();
    let mut total=0u64;
    let mut previous:Option<&str>=None;
    for r in &m.files{
        if !valid_name(&r.name)||!names.insert(r.name.as_str())
            ||previous.is_some_and(|p|p>=r.name.as_str())
            ||r.size==0||r.size>MAX_FILE||decode(&r.sha256).is_err(){return false}
        total=match total.checked_add(r.size){Some(n) if n<=MAX_TOTAL=>n,_=>return false};
        previous=Some(&r.name);
    }
    if !names.contains("model")||!names.contains("lex")
        ||!(names.contains("vocab")||(names.contains("srcvocab")&&names.contains("trgvocab")))
        ||(names.contains("vocab")&&(names.contains("srcvocab")||names.contains("trgvocab")))
        ||(names.contains("srcvocab")!=names.contains("trgvocab")){return false}
    let Ok(identity)=serde_json::to_vec(&(&m.source,&m.target,&m.files)) else{return false};
    hex(&Sha256::digest(identity))==set_id
}
fn verify_generation(dir:&Path,expected:&Manifest)->Result<(),String>{
    if !validate_manifest(expected,&pair_key(&expected.source,&expected.target),&expected.set_id){return Err("Manifiesto esperado inválido".into())}
    if !real_dir(dir){return Err("Generación no segura".into())}
    let manifest_path=dir.join("manifest.json");
    if !regular(&manifest_path){return Err("Manifiesto ausente o no seguro".into())}
    let manifest_bytes=fs::read(manifest_path).map_err(|e|e.to_string())?;
    if manifest_bytes.len()>65536{return Err("Manifiesto demasiado grande".into())}
    let m:Manifest=serde_json::from_slice(&manifest_bytes).map_err(|e|e.to_string())?;
    if !validate_manifest(&m,&pair_key(&m.source,&m.target),&m.set_id)
        ||serde_json::to_vec(&m).ok()!=serde_json::to_vec(expected).ok(){return Err("La generación existente no coincide".into())}
    for r in &m.files{let p=dir.join(&r.name);if !valid_name(&r.name)||!regular(&p){return Err(format!("Archivo ausente/no seguro: {}",r.name))}let md=fs::metadata(&p).map_err(|e|e.to_string())?;if md.len()!=r.size||md.len()>MAX_FILE{return Err("Tamaño de archivo incorrecto".into())}if !file_hash_matches(&p,&r.sha256)?{return Err("Integridad de generación incorrecta".into())}}
    Ok(())
}
fn file_hash_matches(path:&Path,expected:&str)->Result<bool,String>{
    let expected=decode(expected)?;
    let mut file=File::open(path).map_err(|e|e.to_string())?;
    let metadata=file.metadata().map_err(|e|e.to_string())?;
    if !metadata.is_file()||metadata.len()==0||metadata.len()>MAX_FILE{return Ok(false)}
    let mut hasher=Sha256::new();
    let mut buffer=[0u8;64*1024];
    loop{
        let read=file.read(&mut buffer).map_err(|e|e.to_string())?;
        if read==0{break}
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().as_slice()==expected.as_slice())
}
fn create_staging(parent:&Path)->Result<PathBuf,String>{for _ in 0..32{let p=parent.join(format!(".stage-{}-{}",std::process::id(),SEQ.fetch_add(1,Ordering::Relaxed)));match fs::create_dir(&p){Ok(())=>{if let Err(error)=private_dir(&p){let _=fs::remove_dir(&p);return Err(error)}return Ok(p)},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(e.to_string())}}Err("No se pudo reservar staging".into())}
fn atomic_replace(parent:&Path,name:&str,bytes:&[u8])->Result<(),String>{
    for _ in 0..32{let p=parent.join(format!(".pointer-{}-{}.tmp",std::process::id(),SEQ.fetch_add(1,Ordering::Relaxed)));match OpenOptions::new().write(true).create_new(true).open(&p){Ok(mut f)=>{let r=(||{private_file(&f)?;f.write_all(bytes).map_err(|e|e.to_string())?;f.sync_all().map_err(|e|e.to_string())?;drop(f);fs::rename(&p,parent.join(name)).map_err(|e|e.to_string())?;sync_dir(parent)})();if r.is_err(){let _=fs::remove_file(p);}return r},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(e.to_string())}}
    Err("No se pudo reservar puntero temporal".into())
}
fn ensure_dir(p:&Path)->Result<(),String>{match fs::symlink_metadata(p){Ok(m) if m.is_dir()&&!m.file_type().is_symlink()=>{},Ok(_)=>return Err("Raíz de modelos no segura".into()),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>fs::create_dir_all(p).map_err(|e|e.to_string())?,Err(e)=>return Err(e.to_string())}private_dir(p)}
fn ensure_child(parent:&Path,p:&Path)->Result<(),String>{match fs::symlink_metadata(p){Ok(m) if m.is_dir()&&!m.file_type().is_symlink()=>Ok(()),Ok(_)=>Err("Directorio hijo no seguro".into()),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{fs::create_dir(p).map_err(|e|e.to_string())?;private_dir(p)?;sync_dir(parent)},Err(e)=>Err(e.to_string())}}
fn real_dir(p:&Path)->bool{fs::symlink_metadata(p).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink())}
fn regular(p:&Path)->bool{fs::symlink_metadata(p).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink())}
fn language(s:&str)->Result<(),String>{
    let mut parts=s.split('-');
    let first=parts.next().unwrap_or_default();
    if !(2..=3).contains(&first.len())||!first.bytes().all(|b|b.is_ascii_alphabetic())
        ||!parts.all(|part|(2..=8).contains(&part.len())&&part.bytes().all(|b|b.is_ascii_alphanumeric())){
        Err("Etiqueta de idioma inválida".into())
    }else{Ok(())}
}
fn pair_key(source:&str,target:&str)->String{format!("{}-{}",hex(source.as_bytes()),hex(target.as_bytes()))}
fn valid_pair(s:&str)->bool{
    let Some((a,b))=s.split_once('-') else{return false};
    if a.is_empty()||b.is_empty()||a.len()%2!=0||b.len()%2!=0{return false}
    let decode_tag=|part:&str|->Option<String>{
        let mut bytes=Vec::with_capacity(part.len()/2);
        for chunk in part.as_bytes().chunks_exact(2){bytes.push((nibble(chunk[0])?<<4)|nibble(chunk[1])?)}
        String::from_utf8(bytes).ok()
    };
    decode_tag(a).is_some_and(|tag|language(&tag).is_ok())&&decode_tag(b).is_some_and(|tag|language(&tag).is_ok())
}
fn valid_name(s:&str)->bool{matches!(s,"model"|"lex"|"vocab"|"srcvocab"|"trgvocab"|"qualityModel")}
fn valid_id(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn decode(s:&str)->Result<[u8;32],String>{if s.len()!=64||!s.bytes().all(|b|b.is_ascii_hexdigit()){return Err("SHA-256 inválido".into())}let mut a=[0;32];for(i,c)in s.as_bytes().chunks_exact(2).enumerate(){a[i]=(nibble(c[0]).ok_or("SHA inválido")?<<4)|nibble(c[1]).ok_or("SHA inválido")?}Ok(a)}
fn nibble(b:u8)->Option<u8>{match b{b'0'..=b'9'=>Some(b-b'0'),b'a'..=b'f'=>Some(b-b'a'+10),b'A'..=b'F'=>Some(b-b'A'+10),_=>None}}
fn hex(b:&[u8])->String{const H:&[u8;16]=b"0123456789abcdef";let mut s=String::new();for x in b{s.push(H[(x>>4)as usize]as char);s.push(H[(x&15)as usize]as char)}s}
fn sync_dir(p:&Path)->Result<(),String>{File::open(p).and_then(|f|f.sync_all()).map_err(|e|e.to_string())}
fn new_private_file(p:&Path)->Result<File,String>{let f=OpenOptions::new().write(true).create_new(true).open(p).map_err(|e|e.to_string())?;private_file(&f)?;Ok(f)}
#[cfg(unix)]fn private_dir(p:&Path)->Result<(),String>{use std::os::unix::fs::PermissionsExt;fs::set_permissions(p,fs::Permissions::from_mode(0o700)).map_err(|e|e.to_string())}
#[cfg(not(unix))]fn private_dir(_: &Path)->Result<(),String>{Ok(())}
#[cfg(unix)]fn private_file(f:&File)->Result<(),String>{use std::os::unix::fs::PermissionsExt;f.set_permissions(fs::Permissions::from_mode(0o600)).map_err(|e|e.to_string())}
#[cfg(not(unix))]fn private_file(_: &File)->Result<(),String>{Ok(())}

#[cfg(test)]mod tests{
use super::*;use std::sync::atomic::{AtomicU64,Ordering};static ID:AtomicU64=AtomicU64::new(0);
fn root()->PathBuf{let p=std::env::temp_dir().join(format!("kalsit-store-{}-{}",std::process::id(),ID.fetch_add(1,Ordering::Relaxed)));fs::create_dir(&p).unwrap();p}
fn inputs()->Vec<(String,Vec<u8>)>{vec![("model".into(),b"model-data".to_vec()),("lex".into(),b"lex-data".to_vec()),("vocab".into(),b"vocab-data".to_vec())]}
fn borrowed<'a>(data:&'a [(String,Vec<u8>)],hashes:&'a [String])->Vec<ModelFileInput<'a>>{data.iter().zip(hashes).map(|((n,b),h)|ModelFileInput{name:n,bytes:b,expected_sha256:h}).collect()}
#[test]fn installs_and_resolves_verified_generation(){let root=root();let data=inputs();let hashes:Vec<_>=data.iter().map(|(_,b)|hex(&Sha256::digest(b))).collect();let refs=borrowed(&data,&hashes);install_model_set(&root,"es","en",&refs).unwrap();assert_eq!(fs::read(resolve_active_file(&root,"6573-656e/model").unwrap()).unwrap(),b"model-data");assert!(resolve_active_file(&root,"6573-656e/unknown").is_none());fs::remove_dir_all(root).unwrap();}
#[test]fn regional_language_tags_have_unambiguous_keys(){let root=root();let data=inputs();let hashes:Vec<_>=data.iter().map(|(_,b)|hex(&Sha256::digest(b))).collect();let refs=borrowed(&data,&hashes);install_model_set(&root,"pt-BR","zh-Hans",&refs).unwrap();let key=pair_key("pt-BR","zh-Hans");assert_eq!(key,"70742d4252-7a682d48616e73");assert!(resolve_active_file(&root,&format!("{key}/model")).is_some());fs::remove_dir_all(root).unwrap();}
#[test]fn failed_install_keeps_previous_active_set(){let root=root();let data=inputs();let hashes:Vec<_>=data.iter().map(|(_,b)|hex(&Sha256::digest(b))).collect();let refs=borrowed(&data,&hashes);let original=install_model_set(&root,"es","en",&refs).unwrap();let bad_hashes=vec!["0".repeat(64);3];let bad=borrowed(&data,&bad_hashes);assert!(install_model_set(&root,"es","en",&bad).is_err());let active=resolve_active_file(&root,"6573-656e/model").unwrap();assert_eq!(fs::read(active).unwrap(),b"model-data");let pointer:Pointer=serde_json::from_slice(&fs::read(root.join("6573-656e/active.json")).unwrap()).unwrap();assert_eq!(pointer.set_id,original);fs::remove_dir_all(root).unwrap();}
#[test]fn rejects_duplicate_manifest_entries(){let root=root();let data=inputs();let hashes:Vec<_>=data.iter().map(|(_,b)|hex(&Sha256::digest(b))).collect();let refs=borrowed(&data,&hashes);install_model_set(&root,"es","en",&refs).unwrap();let dir=resolve_active_file(&root,"6573-656e/model").unwrap().parent().unwrap().to_path_buf();let path=dir.join("manifest.json");let mut m:Manifest=serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();m.files.push(m.files[0].clone());fs::write(path,serde_json::to_vec(&m).unwrap()).unwrap();assert!(resolve_active_file(&root,"6573-656e/model").is_none());fs::remove_dir_all(root).unwrap();}
#[test]fn rejects_tampered_file(){let root=root();let data=inputs();let hashes:Vec<_>=data.iter().map(|(_,b)|hex(&Sha256::digest(b))).collect();let refs=borrowed(&data,&hashes);install_model_set(&root,"es","en",&refs).unwrap();let file=resolve_active_file(&root,"6573-656e/model").unwrap();fs::write(file,b"tampered").unwrap();assert!(resolve_active_file(&root,"6573-656e/model").is_none());fs::remove_dir_all(root).unwrap();}
}
