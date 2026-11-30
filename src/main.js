const { invoke } = window.__TAURI__.core;

let inputEl, listEl, errorEl;

function render(notes) {

  listEl.innerHTML = "";

  for (const note of notes) {
    const li = document.createElement("li");
    li.textContent = note.text;

    const del = document.createElement("button");
    del.textContent = "x";
    del.addEventListener("click", () => removeNote(note.id))

    li.appendChild(del);
    listEl.appendChild(li)

  }

}

async function removeNote(id) {
  await invoke("delete_note", { id })
  await refresh();
}

async function refresh() {
  render(await invoke("list_notes"))
}

async function addNote() {
  try {
    await invoke("add_note", { noteText: inputEl.value })
    inputEl.value = "";
    errorEl.textContent = "";
    await refresh();
  } catch (err) {
    errorEl.textContent = err;
  }
}

window.addEventListener("DOMContentLoaded", async() => {
  inputEl = document.querySelector("#note-input")
  listEl = document.querySelector("#note-list")
  errorEl = document.querySelector("#error")

  document.querySelector("#note-form").addEventListener("submit", 
    (event) => {
      event.preventDefault()
        addNote()
    }
  )

  await refresh();
})