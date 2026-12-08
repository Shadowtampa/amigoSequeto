# Amigo Sequeto

Sorteio de amigo secreto da família. PWA mobile-first, em pt-BR, publicado em `https://amigosequeto.lugom.dev`.

O nome é escrito errado de propósito.

## Glossário

| Termo | Significado |
|---|---|
| **Coordenador** | Único usuário com login (credenciais no `.env`). Cadastra tudo, cria eventos e sorteia. Também é uma Pessoa e participa do sorteio como qualquer outra. |
| **Pessoa** | Cadastro global, reaproveitado entre eventos: nome, foto, WhatsApp (opcional), grupo (opcional) e lista de presentes. |
| **Grupo** | Núcleo familiar ou casal. Pessoas do mesmo grupo nunca se tiram. Global. |
| **Lista de presentes** | Sugestões de presente que pertencem à Pessoa (não ao evento). Uma por linha, com link opcional. Só o Coordenador edita. |
| **Evento** | Um amigo secreto: nome, data, preço limite e participantes (Pessoas escolhidas). |
| **Sorteio** | Resultado de um evento: um ciclo único que passa por todos os participantes. |
| **Link secreto** | URL individual com token longo e aleatório. Quem tem o link é a pessoa. Única forma de o participante entrar. |
| **Participante** | Pessoa dentro de um evento. Só abre o link e vê quem tirou. |

## Regras

### Privacidade
- Cada participante vê **só** quem ele tirou: foto, nome e lista de presentes dessa pessoa.
- **Ninguém vê os pares**, nem o Coordenador. A interface do Coordenador nunca mostra quem tirou quem.
- O Coordenador vê só o status por participante: ✅ abriu ou ⏳ ainda não abriu.
- A mensagem do WhatsApp leva o link, nunca o nome sorteado.

### Sorteio
- Mínimo de 3 participantes.
- **Ciclo único**: A → B → C → … → A. Nunca há par fechado (A tira B e B tira A).
- Pessoas do mesmo Grupo não se tiram.
- Se nenhum ciclo único respeita os grupos, o sorteio é bloqueado com mensagem clara (ex.: "Não dá pra sortear: a Família Silva tem muita gente."). Não existe plano B com pares fechados.
- Mudou a lista de participantes depois do sorteio: o sorteio é refeito e os links antigos morrem.
- O Coordenador pode **excluir o sorteio**: todos os links morrem, o evento continua e pode ser sorteado de novo.

### Participante
- Abre o link e, na primeira vez, toca em "🎁 Revelar" e vê uma animação curta. Depois disso, o `localStorage` guarda que já viu, e os próximos acessos mostram direto, sem botão nem animação. Sem `localStorage`, só repete a animação.
- Pode rever quantas vezes quiser. Nada de "confirme que quer ver".
- Info do evento (nome, data, preço limite) discreta no rodapé.

### Convite no WhatsApp
- Link `wa.me/<número>?text=...` com template fixo, cheio de emojis, sem prévia editável.
- Pessoa sem número: botão "copiar mensagem".

### Ciclo de vida
- Links não expiram. O evento existe até o Coordenador excluir.

## Visual
- Tema natalino fixo (vermelho, verde, dourado), minimalista.
- Foto da família como banner da home. Fotos das pessoas em círculo.
- Sem exagero de acessibilidade: o minimalismo basta.

## Fora do escopo
Quadro Kanban, aviso de deploy no WhatsApp, registry de imagens, WhatsApp Business API, participante editando a própria lista, vários coordenadores.
