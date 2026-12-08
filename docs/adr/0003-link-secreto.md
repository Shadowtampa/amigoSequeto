# 3. Participante entra por link secreto; ninguém vê os pares

Data: 2026-12-08. Status: aceito.

## Contexto
Público inclui a terceira idade. Requisito central: cada um só vê o próprio amigo secreto.

## Decisão
- Participante não tem login. Cada participação de um evento tem um token aleatório longo (≥ 128 bits), enviado no link pelo WhatsApp.
- O token fica no banco como está: o Coordenador precisa reenviar o mesmo link quantas vezes quiser, o que um hash não permitiria.
- "Abriu" é marcado no toque em Revelar, não no carregamento da página (a prévia do WhatsApp carrega o link).
- O Coordenador (login único via `.env`) nunca vê os pares na interface: só o status abriu/não abriu.
- Excluir o sorteio invalida todos os links.

## Consequências
- Quem recebe um link encaminhado vê o amigo secreto daquela pessoa. Aceito.
- O Coordenador manipula o link de cada um para enviar; se abrir o de outra pessoa, verá o amigo dela. A interface não mostra os pares, mas não impede isso.
- Os tokens aparecem no log de requisições do app, no servidor.
- O Coordenador tem acesso ao servidor e ao banco; a garantia é de interface, não criptográfica. Aceito.
