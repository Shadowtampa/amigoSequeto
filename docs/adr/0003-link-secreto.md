# 3. Participante entra por link secreto; ninguém vê os pares

Data: 2026-12-08. Status: aceito.

## Contexto
Público inclui a terceira idade. Requisito central: cada um só vê o próprio amigo secreto.

## Decisão
- Participante não tem login. Cada participação de um evento tem um token aleatório longo (≥ 128 bits), enviado no link pelo WhatsApp.
- Só o hash do token fica no banco; o link é mostrado ao Coordenador para envio.
- O Coordenador (login único via `.env`) nunca vê os pares na interface: só o status abriu/não abriu.
- Excluir o sorteio invalida todos os links.

## Consequências
- Quem recebe um link encaminhado vê o amigo secreto daquela pessoa. Aceito.
- O Coordenador tem acesso ao servidor e ao banco; a garantia é de interface, não criptográfica. Aceito.
