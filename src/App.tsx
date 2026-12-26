import { useState } from "react";

function App() {
  const [greetMsg, setGreetMsg] = useState("");
  const [name, setName] = useState("");

  async function greet() {
    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    const { invoke } = await import("@tauri-apps/api/core");
    setGreetMsg(await invoke("greet", { name }));
  }

  return (
    <main className="container">
      <h1>Open3DS Maker</h1>
      <p>
        Game builder for Nintendo 3DS homebrew — CIA output, dual-screen and
        touch support.
      </p>
      <div className="row">
        <input
          id="greet-input"
          onChange={(e) => setName(e.currentTarget.value)}
          placeholder="Enter a name..."
        />
        <button id="greet-button" onClick={greet}>
          Greet
        </button>
      </div>
      {greetMsg && <p id="greet-response">{greetMsg}</p>}
    </main>
  );
}

export default App;
