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
