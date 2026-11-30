use serde::{Deserialize, Serialize};
//standard lib for converting data to and from JSON
use std::sync::Mutex;
//mutex handles memory, save states
use std::path::PathBuf;
use std::fs;
use tauri::{AppHandle, Manager, State};

#[derive(Serialize, Deserialize, Clone)]
struct Note {
    id: u32,
    text: String,
}
//structure of a note with data types

#[derive(Serialize, Deserialize, Default)]
struct NoteStore {
    notes: Vec<Note>,
    next_id: u32
}
//storing notes in memory structure

#[tauri::command]
fn make_note(note_text: String) -> Result<Note, String> {
    let text = note_text.trim().to_string();
    if text.is_empty() {
        return Err("Note text cannot be empty.".into());
    }

    Ok(Note { id: 0, text })
}

#[tauri::command]
fn add_note(app: AppHandle, state: State<'_, Mutex<NoteStore>>, note_text: String)
    -> Result <Note, String> 
{
    let text = note_text.trim().to_string();
    if text.is_empty() {
        return Err("A note cannot be empty".into())

    };

    let mut store = state.lock().map_err(
        |e| e.to_string()
    )?;

    //borrowing logic (wait til done)
    //log failure -> string err

    store.next_id += 1;
    let note = Note { id: store.next_id, text };

    store.notes.push(note.clone());
    save(&app, &store)?;
    Ok(note)

}

#[tauri::command]
fn list_notes(state: State<'_, Mutex<NoteStore>>) -> Result<Vec<Note>, String> {
    let store = state.lock().map_err(|e| e.to_string())?;
    Ok(store.notes.clone())
}

fn notes_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("notes.json"))
}

fn save(app: &AppHandle, store: &NoteStore) -> Result<(), String> {
    let path = notes_file(app)?;
    let json = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;

    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(())
}

fn load(app: &AppHandle) -> NoteStore {
    notes_file(app)
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

#[tauri::command]
fn delete_note(app: AppHandle, state: State<'_, Mutex<NoteStore>>, id: u32) -> Result<(), String> {
    let mut store = state.lock().map_err(|e| e.to_string())?;
    store.notes.retain(|note| note.id != id);
    save(&app, &store)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let store = load(app.handle());
            app.manage(Mutex::new(store));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            make_note,
            add_note,
            list_notes,
            delete_note
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
