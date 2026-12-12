const { invoke } = window.__TAURI__.core;

const form = document.getElementById("url-form");
const input = document.getElementById("url-input");

form.addEventListener("submit", async (e) => {
  e.preventDefault();
  const query = input.value.trim();
  if (!query) return;

  try {
    const resolvedUrl = await invoke("navigate", { url: query });
    input.value = resolvedUrl;
  } catch (err) {
    console.error("Erreur navigation Lys :", err);
  }
});

document.getElementById("btn-back").addEventListener("click", () => invoke("nav_action", { action: "back" }));
document.getElementById("btn-forward").addEventListener("click", () => invoke("nav_action", { action: "forward" }));
document.getElementById("btn-reload").addEventListener("click", () => invoke("nav_action", { action: "reload" }));
document.getElementById("btn-home").addEventListener("click", () => {
  input.value = "https://cira.ca";
  invoke("nav_action", { action: "home" });
});
