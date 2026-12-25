#!/usr/bin/env python3
"""Export a Joplin desktop profile (database.sqlite + resources) to the JSON the Blood importer reads.

Usage: python3 export.py [JOPLIN_PROFILE_DIR] [OUTPUT_JSON]
Defaults: ~/.config/joplin-desktop  ->  joplin-export.json
Only reads the database (opened read-only); Joplin is not modified.
"""
import json
import os
import sqlite3
import sys

profile = os.path.expanduser(sys.argv[1] if len(sys.argv) > 1 else "~/.config/joplin-desktop")
out_path = sys.argv[2] if len(sys.argv) > 2 else "joplin-export.json"
db_path = os.path.join(profile, "database.sqlite")
resources_dir = os.path.join(profile, "resources")

conn = sqlite3.connect(f"file:{db_path}?mode=ro", uri=True)
conn.row_factory = sqlite3.Row
notes = []
for row in conn.execute(
    """
    SELECT n.title, n.body, COALESCE(f.title, '') AS notebook,
           n.is_todo, n.todo_completed, n.updated_time
    FROM notes n
    LEFT JOIN folders f ON f.id = n.parent_id
    WHERE n.deleted_time = 0
    ORDER BY n.updated_time ASC, n.id ASC
    """
):
    notes.append({
        "title": row["title"] or "",
        "body": row["body"] or "",
        "notebook": row["notebook"] or "",
        "is_todo": int(row["is_todo"] or 0),
        "todo_completed": int(row["todo_completed"] or 0),
        "updated_time": int(row["updated_time"] or 0),
    })

resources = []
for row in conn.execute("SELECT id, title FROM resources"):
    rid = row["id"]
    for name in os.listdir(resources_dir) if os.path.isdir(resources_dir) else []:
        if name == rid or name.startswith(rid + "."):
            resources.append({"id": rid, "filename": name, "path": os.path.join(resources_dir, name)})
            break
conn.close()

with open(out_path, "w", encoding="utf-8") as fh:
    json.dump({"notes": notes, "resources": resources}, fh, ensure_ascii=False, indent=2)
print(f"Exported {len(notes)} notes, {len(resources)} resources -> {out_path}")
