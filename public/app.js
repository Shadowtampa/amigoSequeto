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

// Searchable group field: type to filter, or create the group when nothing matches.
// The <select> stays as the submitted value (and as the fallback without JavaScript).
const seletor = document.querySelector("select[data-combo]");
if (seletor) {
    const novo = seletor.form.elements.novo_grupo;
    const grupos = [...seletor.options].filter((o) => o.value).map((o) => ({ id: o.value, nome: o.text.trim() }));
    const igual = (texto) => texto.trim().toLowerCase();
    const semAcento = (texto) => igual(texto).normalize("NFD").replace(/\p{Diacritic}/gu, "");

    const campo = document.createElement("input");
    campo.id = seletor.id;
    campo.autocomplete = "off";
    campo.placeholder = "Sem grupo. Digite para buscar ou criar";
    campo.maxLength = 80;
    campo.setAttribute("role", "combobox");
    campo.setAttribute("aria-controls", "grupo-opcoes");
    campo.setAttribute("aria-expanded", "false");

    const lista = document.createElement("ul");
    lista.id = "grupo-opcoes";
    lista.setAttribute("role", "listbox");
    lista.hidden = true;

    const dica = document.createElement("small");
    dica.className = "dica";

    seletor.removeAttribute("id");
    seletor.hidden = true;
    seletor.after(campo, lista, dica);
    campo.value = novo.value || (seletor.value ? seletor.selectedOptions[0].text.trim() : "");

    let opcoes = [];
    let marcada = -1;

    // Keeps the submitted fields in step with what is written, even if nothing is tapped.
    const sincronizar = () => {
        const achado = grupos.find((g) => igual(g.nome) === igual(campo.value));
        seletor.value = achado ? achado.id : "";
        novo.value = achado ? "" : campo.value.trim();
        dica.textContent = novo.value ? `Grupo novo: “${novo.value}” será criado ao salvar.` : "";
    };

    const fechar = () => {
        lista.hidden = true;
        campo.setAttribute("aria-expanded", "false");
        campo.removeAttribute("aria-activedescendant");
    };

    const escolher = (opcao) => {
        campo.value = opcao.valor;
        sincronizar();
        fechar();
    };

    const marcar = (i) => {
        marcada = i;
        [...lista.children].forEach((li, n) => li.setAttribute("aria-selected", String(n === i)));
        if (lista.children[i]) {
            campo.setAttribute("aria-activedescendant", lista.children[i].id);
            lista.children[i].scrollIntoView({ block: "nearest" });
        }
    };

    const abrir = (filtro) => {
        const busca = semAcento(filtro);
        opcoes = grupos.filter((g) => semAcento(g.nome).includes(busca)).map((g) => ({ texto: g.nome, valor: g.nome }));
        if (!busca) opcoes.unshift({ texto: "Sem grupo", valor: "" });
        if (busca && !grupos.some((g) => igual(g.nome) === igual(filtro))) {
            opcoes.push({ texto: `➕ Criar novo grupo “${filtro.trim()}”`, valor: filtro.trim(), criar: true });
        }

        lista.replaceChildren(...opcoes.map((opcao, i) => {
            const li = document.createElement("li");
            li.id = `grupo-opcao-${i}`;
            li.setAttribute("role", "option");
            li.textContent = opcao.texto;
            if (opcao.criar) li.className = "criar";
            li.addEventListener("mousedown", (e) => e.preventDefault());
            li.addEventListener("click", () => escolher(opcao));
            return li;
        }));
        lista.hidden = false;
        campo.setAttribute("aria-expanded", "true");
        marcar(busca ? 0 : -1);
    };

    // On focus every group is listed; filtering starts when the person types.
    campo.addEventListener("focus", () => { campo.select(); abrir(""); });
    campo.addEventListener("click", () => { if (lista.hidden) abrir(""); });
    campo.addEventListener("input", () => { sincronizar(); abrir(campo.value); });
    campo.addEventListener("blur", fechar);
    campo.addEventListener("keydown", (e) => {
        if (e.key === "ArrowDown" || e.key === "ArrowUp") {
            e.preventDefault();
            if (lista.hidden) return abrir("");
            const passo = e.key === "ArrowDown" ? 1 : -1;
            marcar((Math.max(marcada, passo > 0 ? -1 : 0) + passo + opcoes.length) % opcoes.length);
        } else if (e.key === "Enter" && !lista.hidden) {
            e.preventDefault();
            if (opcoes[marcada]) escolher(opcoes[marcada]);
            else fechar();
        } else if (e.key === "Escape") {
            fechar();
        }
    });
    sincronizar();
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
