//! SQLite format shared with MedLedger 2.3/2.4. Do not alter its tables during migration.
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::{fs, io::Write, path::{Path, PathBuf}};

pub struct Ledger {
    pub db: Connection,
    pub folder: PathBuf,
}

impl Ledger {
    pub fn open(folder: impl AsRef<Path>) -> Result<Self, String> {
        let folder = folder.as_ref().to_path_buf();
        fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let db = Connection::open(folder.join("clinic.sqlite")).map_err(|e| e.to_string())?;
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;
            CREATE TABLE IF NOT EXISTS ledger (id INTEGER PRIMARY KEY CHECK(id=1),payload TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS requests (id TEXT PRIMARY KEY, hash TEXT NOT NULL, result TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS sync_config (id INTEGER PRIMARY KEY CHECK(id=1),payload TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS sync_events (id TEXT PRIMARY KEY,payload TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS central_outbox (id TEXT PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS medical_files (hash TEXT PRIMARY KEY,payload TEXT NOT NULL,uploaded INTEGER NOT NULL DEFAULT 0);
            CREATE TABLE IF NOT EXISTS local_accounts (id INTEGER PRIMARY KEY,payload TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS native_preferences (id INTEGER PRIMARY KEY CHECK(id=1),payload TEXT NOT NULL);")
            .map_err(|e| e.to_string())?;
        let initial = json!({"medical":[],"medicines":[],"employees":[],"issues":[],"movements":[],"settings":{"hotel":"Hotel Staff Clinic","width":"80"}});
        db.execute("INSERT OR IGNORE INTO ledger(id,payload) VALUES(1,?1)", params![initial.to_string()]).map_err(|e| e.to_string())?;
        Ok(Self { db, folder })
    }

    pub fn read(&self) -> Result<Value, String> {
        let payload: String = self.db.query_row("SELECT payload FROM ledger WHERE id=1", [], |row| row.get(0)).map_err(|e| e.to_string())?;
        serde_json::from_str(&payload).map_err(|e| e.to_string())
    }

    pub fn config(&self) -> Result<Option<Value>, String> {
        let payload: Option<String> = self.db.query_row("SELECT payload FROM sync_config WHERE id=1", [], |row| row.get(0)).optional().map_err(|e| e.to_string())?;
        payload.map(|s| serde_json::from_str(&s).map_err(|e| e.to_string())).transpose()
    }

    pub fn appearance(&self) -> Result<Value, String> {
        let payload: Option<String> = self.db.query_row("SELECT payload FROM native_preferences WHERE id=1", [], |row| row.get(0)).optional().map_err(|e| e.to_string())?;
        payload.map(|s| serde_json::from_str(&s).map_err(|e| e.to_string())).transpose().map(|v| v.unwrap_or_else(||json!({"dark":true,"font":"Default","scale":1.0,"printer":""})))
    }

    pub fn save_appearance(&self, appearance: &Value) -> Result<(), String> {
        self.db.execute("INSERT INTO native_preferences(id,payload) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload", params![appearance.to_string()]).map_err(|e|e.to_string())?;
        Ok(())
    }

    pub fn events(&self) -> Result<Vec<Value>, String> {
        let mut query=self.db.prepare("SELECT payload FROM sync_events ORDER BY rowid").map_err(|e| e.to_string())?;
        let rows=query.query_map([],|r|r.get::<_,String>(0)).map_err(|e|e.to_string())?;
        rows.map(|r|serde_json::from_str(&r.map_err(|e|e.to_string())?).map_err(|e|e.to_string())).collect()
    }

    pub fn envelope(&self) -> Result<Value, String> {
        let state=self.read()?;
        let mut files=Vec::new();let mut missing=Vec::new();
        if let Some(medical)=state.get("medical").and_then(Value::as_array) {
            let mut hashes=std::collections::BTreeSet::new();
            for record in medical {if record.get("kind").and_then(Value::as_str)==Some("lab") {
                if let Some(hash)=record.pointer("/file/hash").and_then(Value::as_str) {hashes.insert(hash.to_owned());}
            }}
            for hash in hashes {
                let payload:Option<String>=self.db.query_row("SELECT payload FROM medical_files WHERE hash=?1",params![hash],|r|r.get(0)).optional().map_err(|e|e.to_string())?;
                if let Some(payload)=payload {files.push(serde_json::from_str::<Value>(&payload).map_err(|e|e.to_string())?);}else{missing.push(hash);}
            }
        }
        Ok(json!({"format":"MedLedger Local","version":1,"exportedAt":now_iso(),"state":state,"files":files,"missingFiles":missing}))
    }

    pub fn backup_to(&self, file: &Path) -> Result<(),String> {
        let temporary=file.with_extension(format!("{}.tmp",uuid::Uuid::new_v4()));
        let result=(|| {
            let mut output=fs::OpenOptions::new().write(true).create_new(true).open(&temporary).map_err(|e|e.to_string())?;
            let content=serde_json::to_vec_pretty(&self.envelope()?).map_err(|e|e.to_string())?;
            output.write_all(&content).map_err(|e|e.to_string())?;
            output.sync_all().map_err(|e|e.to_string())?;
            fs::rename(&temporary,file).map_err(|e|e.to_string())
        })();
        if result.is_err(){let _=fs::remove_file(&temporary);}result
    }
}

fn now_iso()->String {chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis,true)}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opens_old_schema_and_exports_scans() {
        let folder=std::env::temp_dir().join(format!("medledger-rust-{}",uuid::Uuid::new_v4()));
        let ledger=Ledger::open(&folder).unwrap();
        ledger.save_appearance(&json!({"dark":false,"font":"Monospace","scale":1.2,"printer":"Test printer"})).unwrap();
        assert_eq!(ledger.appearance().unwrap()["font"],"Monospace");
        let mut state=ledger.read().unwrap();
        state["medical"]=json!([{"id":"lab-1","kind":"lab","file":{"hash":"abc"}}]);
        ledger.db.execute("UPDATE ledger SET payload=?1 WHERE id=1",params![state.to_string()]).unwrap();
        ledger.db.execute("INSERT INTO medical_files VALUES(?1,?2,0)",params!["abc",json!({"hash":"abc","data":"AAAA"}).to_string()]).unwrap();
        let destination=folder.join("backup.json");
        ledger.backup_to(&destination).unwrap();
        let backup:Value=serde_json::from_slice(&fs::read(destination).unwrap()).unwrap();
        assert_eq!(backup["format"],"MedLedger Local");
        assert_eq!(backup["files"][0]["hash"],"abc");
        assert!(backup["exportedAt"].as_str().unwrap().ends_with('Z'));
        drop(ledger);fs::remove_dir_all(folder).unwrap();
    }
}
