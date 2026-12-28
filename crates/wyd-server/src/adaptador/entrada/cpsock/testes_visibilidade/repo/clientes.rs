//! Clientes fixos dos cenários de visibilidade.

#[derive(Clone, Copy)]
pub(super) struct ClienteDeTeste {
    pub(super) login: &'static str,
    pub(super) conta: u64,
    pub(super) sessao: u64,
    pub(super) personagem: u64,
    pub(super) nome: &'static str,
    pub(super) pos_x: i16,
    pub(super) pos_y: i16,
}

pub(super) const DOIS: &[ClienteDeTeste] = &[
    ClienteDeTeste {
        login: "teste01",
        conta: 7,
        sessao: 11,
        personagem: 33,
        nome: "Aprendiz",
        pos_x: 2116,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste02",
        conta: 8,
        sessao: 12,
        personagem: 34,
        nome: "Caçadora",
        pos_x: 2120,
        pos_y: 2100,
    },
];

pub(super) const TRES: &[ClienteDeTeste] = &[
    ClienteDeTeste {
        login: "teste01",
        conta: 7,
        sessao: 11,
        personagem: 33,
        nome: "Aprendiz",
        pos_x: 2116,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste02",
        conta: 8,
        sessao: 12,
        personagem: 34,
        nome: "Caçadora",
        pos_x: 2120,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste03",
        conta: 9,
        sessao: 13,
        personagem: 35,
        nome: "Guerreiro",
        pos_x: 2133,
        pos_y: 2100,
    },
];

pub(super) const CINCO: &[ClienteDeTeste] = &[
    ClienteDeTeste {
        login: "teste01",
        conta: 7,
        sessao: 11,
        personagem: 33,
        nome: "Aprendiz",
        pos_x: 2116,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste02",
        conta: 8,
        sessao: 12,
        personagem: 34,
        nome: "Caçadora",
        pos_x: 2120,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste03",
        conta: 9,
        sessao: 13,
        personagem: 35,
        nome: "Guerreiro",
        pos_x: 2101,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste04",
        conta: 10,
        sessao: 14,
        personagem: 36,
        nome: "Feiticeira",
        pos_x: 2133,
        pos_y: 2100,
    },
    ClienteDeTeste {
        login: "teste05",
        conta: 11,
        sessao: 15,
        personagem: 37,
        nome: "Mago",
        pos_x: 1044,
        pos_y: 1724,
    },
];
