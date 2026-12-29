//! Os erros do app, com a mensagem que aparece para quem usa.
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Sem resposta do GitHub. Verifique a internet e tente de novo.")]
    Offline,
    /// `reset` é o horário Unix em que o GitHub volta a aceitar consultas, se ele informou.
    #[error("O GitHub limitou as consultas por enquanto. O app tenta de novo mais tarde.")]
    RateLimited { reset: Option<u64> },
    #[error("O GitHub recusou o token. Confira ou remova o token nas configurações.")]
    BadToken,
    #[error("O repositório {0} não existe ou é privado.")]
    NotFound(String),
    #[error("O GitHub respondeu com o erro {0}. Tente de novo mais tarde.")]
    Server(u16),
    #[error("O GitHub mandou uma resposta que o app não entendeu.")]
    BadReply,
    #[error("Isso não parece um repositório do GitHub. Use dono/projeto ou o link da página.")]
    BadRepo,
    #[error("O repositório {0} ainda está vazio.")]
    EmptyRepo(String),
    #[error("{0} já está na lista.")]
    AlreadyAdded(String),
    #[error("Isso não parece uma versão de firmware. Use o formato 14.42.")]
    BadFirmware,
    #[error("Isso não parece um endereço da sua rede. Use o formato 192.168.0.10.")]
    BadAddress,
    #[error("Nenhum PS5 respondeu. Ele precisa estar ligado e na mesma rede.")]
    NoConsole,
    #[error("O PS5 não respondeu. Se o endereço dele mudou, procure na rede de novo.")]
    ConsoleSilent,
    #[error("Não deu para ler ou gravar os dados do app: {0}")]
    Io(#[from] std::io::Error),
    #[error("O arquivo com o que já foi visto está ilegível. Apague {0} para recomeçar.")]
    BadState(String),
    #[error("O arquivo de configurações está ilegível. Apague {0} para recomeçar.")]
    BadSettings(String),
}
