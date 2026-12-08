use laravel::prelude::*;

use crate::http::handlers::{eventos, grupos, inicio, participante, pessoas, sessao, sorteios};
use crate::http::middleware::coordenador;

pub fn routes(route: &mut Router) {
    route.get("/", inicio::show);
    route.get("/entrar", sessao::create);
    route.post("/entrar", sessao::store);
    route.get("/s/{token}", participante::show);
    route.post("/s/{token}/aberto", participante::aberto);

    route.middleware(coordenador).group(|route| {
        route.post("/sair", sessao::destroy);
        route.post("/foto-familia", inicio::foto_familia);

        route.get("/pessoas", pessoas::index);
        route.get("/pessoas/nova", pessoas::create);
        route.post("/pessoas", pessoas::store);
        route.get("/pessoas/{pessoa}", pessoas::edit);
        route.put("/pessoas/{pessoa}", pessoas::update);
        route.delete("/pessoas/{pessoa}", pessoas::destroy);

        route.get("/grupos", grupos::index);
        route.post("/grupos", grupos::store);
        route.delete("/grupos/{grupo}", grupos::destroy);

        route.get("/eventos/novo", eventos::create);
        route.post("/eventos", eventos::store);
        route.get("/eventos/{evento}", eventos::show);
        route.get("/eventos/{evento}/editar", eventos::edit);
        route.put("/eventos/{evento}", eventos::update);
        route.delete("/eventos/{evento}", eventos::destroy);
        route.put("/eventos/{evento}/participantes", eventos::participantes);
        route.post("/eventos/{evento}/sorteio", sorteios::store);
        route.delete("/eventos/{evento}/sorteio", sorteios::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
