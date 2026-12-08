use laravel::model::model;
use laravel::time::Timestamp;

/// Núcleo familiar ou casal: quem está no mesmo grupo não se tira.
#[model(table = "grupos")]
pub struct Grupo {
    pub id: i64,
    pub nome: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

const EMOJIS: [&str; 40] = [
    "🍍", "🦊", "🌵", "🚀", "🐙", "🍓", "🦉", "🎸", "🌻", "🐢", "🍉", "⚽", "🦄", "🌈", "🐝", "🥑", "🎨", "🐬", "🍒",
    "🔥", "🐼", "🌙", "🍋", "🦋", "🎲", "🐸", "🥥", "⭐", "🐧", "🍇", "🎺", "🦁", "🍄", "🪁", "🐨", "🥝", "⛵", "🦜",
    "🌽", "🐳",
];

impl Grupo {
    /// Cara de aleatório, mas fixo: o mesmo grupo mostra sempre o mesmo emoji.
    pub fn emoji(&self) -> &'static str {
        emoji_do_grupo(self.id)
    }
}

fn emoji_do_grupo(id: i64) -> &'static str {
    // 17 shares no factor with 40, so 40 consecutive ids never collide...
    EMOJIS[id.wrapping_mul(17).rem_euclid(EMOJIS.len() as i64) as usize]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn cada_grupo_tem_o_seu_emoji() {
        let emojis: HashSet<_> = (1..=40).map(emoji_do_grupo).collect();

        assert_eq!(emojis.len(), 40);
        assert_eq!(emoji_do_grupo(7), emoji_do_grupo(7));
    }
}
