// Copy buttons and confirmation prompts.
document.addEventListener("click", async (e) => {
    const botao = e.target.closest("[data-copiar]");
    if (!botao) return;
    try {
        await navigator.clipboard.writeText(botao.dataset.copiar);
        botao.textContent = "Copiado! ✅";
    } catch {
        window.prompt("Copie a mensagem:", botao.dataset.copiar);
    }
});

document.addEventListener("submit", (e) => {
    const pergunta = e.target.dataset.confirma;
    if (pergunta && !window.confirm(pergunta)) e.preventDefault();
});

// Photo fields accept a pasted image (Ctrl+V), such as a screenshot never saved to disk.
const campoFoto = document.querySelector('input[type=file][name="foto"]');
if (campoFoto) {
    const previa = document.createElement("img");
    previa.className = "previa";
    previa.alt = "Prévia da foto";
    previa.hidden = true;
    campoFoto.after(previa);

    const mostrarPrevia = () => {
        const arquivo = campoFoto.files[0];
        URL.revokeObjectURL(previa.src);
        previa.hidden = !arquivo;
        if (arquivo) previa.src = URL.createObjectURL(arquivo);
    };
    campoFoto.addEventListener("change", mostrarPrevia);

    document.addEventListener("paste", (e) => {
        const dados = e.clipboardData;
        const imagem = [...dados.files].find((f) => f.type.startsWith("image/"));
        // Text pasted into a text field keeps its normal behaviour.
        const escrevendo = e.target.matches?.("textarea, input:not([type=file])");
        if (!imagem || (escrevendo && dados.types.includes("text/plain"))) return;

        e.preventDefault();
        const lista = new DataTransfer();
        lista.items.add(imagem);
        campoFoto.files = lista.files;
        const gaveta = campoFoto.closest("details");
        if (gaveta) gaveta.open = true;
        mostrarPrevia();
    });
}

// Participant page: the animation plays only on the first reveal on this device.
const caixa = document.getElementById("caixa");
if (caixa) {
    const amigo = document.getElementById("amigo");
    const chave = "revelado:" + caixa.dataset.token;
    const mostrar = () => {
        caixa.hidden = true;
        amigo.hidden = false;
    };
    let viu = false;
    try { viu = localStorage.getItem(chave) === "1"; } catch {}

    if (viu) mostrar();

    document.getElementById("revelar").addEventListener("submit", (e) => {
        e.preventDefault();
        const form = e.target;
        form.querySelector("button").disabled = true;
        fetch(form.action, { method: "POST", body: new FormData(form), redirect: "manual" }).catch(() => {});
        caixa.classList.add("abrindo");
        setTimeout(() => {
            mostrar();
            amigo.classList.add("surgindo");
            try { localStorage.setItem(chave, "1"); } catch {}
        }, 1200);
    });
}

if ("serviceWorker" in navigator) navigator.serviceWorker.register("/sw.js");
