//! IDE do OpenLogic Studio: UI egui sobre o `logic_core`.

use logic_core::{
    compile::{CompileError, compile},
    ir::IrProgram,
    model::Program,
    service::{CoreService, Service},
};
use logic_protocol::{Envelope, ErrorKind, Payload, Request, Response};

/// Repositório local do programa aberto na IDE e ponte com o runtime do core.
#[derive(Debug, Default)]
pub struct CoreRepository {
    program: Program,
    service: Service,
}

impl CoreRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn program(&self) -> &Program {
        &self.program
    }

    pub fn program_mut(&mut self) -> &mut Program {
        &mut self.program
    }

    /// Substitui o programa aberto e descarta o runtime anterior.
    pub fn replace_program(&mut self, program: Program) {
        self.program = program;
        self.service = Service::new();
    }

    pub fn compile(&self) -> Result<IrProgram, CompileError> {
        compile(&self.program)
    }

    /// Compila o modelo e carrega o IR no `Service`, pronto para `Run`/`Poll`.
    pub fn load(&mut self) -> Envelope {
        let bytes = match self
            .compile()
            .and_then(|ir| ir.to_bytes().map_err(|_| CompileError::ProgramTooLarge))
        {
            Ok(bytes) => bytes,
            Err(_) => return err(ErrorKind::BadProgram),
        };
        let Ok(bytes) = heapless::Vec::from_slice(&bytes) else {
            return err(ErrorKind::BadProgram);
        };
        self.service
            .handle(Envelope::new(Payload::Request(Request::LoadIr { bytes })))
    }

    /// Fronteira única de comunicação com o core (`Envelope` → `Envelope`).
    pub fn handle(&mut self, envelope: Envelope) -> Envelope {
        self.service.handle(envelope)
    }
}

fn err(kind: ErrorKind) -> Envelope {
    Envelope::new(Payload::Response(Response::Error(kind)))
}

#[cfg(test)]
mod tests {
    use logic_core::model::{Element, LadderElementKind, Operand, Program, Rung, Tag, Value};
    use logic_protocol::{Envelope, Payload, Request, Response};

    use super::CoreRepository;

    #[test]
    fn load_compiled_program_and_run_scan() {
        let mut repo = CoreRepository::new();
        *repo.program_mut() = Program {
            tags: vec![
                Tag::new(1, "botao", Value::Bool(false)),
                Tag::new(2, "bomba", Value::Bool(false)),
            ],
            rungs: vec![Rung {
                id: 1,
                elements: vec![
                    Element::new(
                        LadderElementKind::NormalOpen,
                        1,
                        1,
                        0,
                        Some(Operand::Tag(1)),
                    ),
                    Element::new(LadderElementKind::SetBool, 1, 5, 0, Some(Operand::Tag(2))),
                ],
            }],
            ..Program::default()
        };

        assert_eq!(
            repo.load().payload,
            Envelope::new(Payload::Response(Response::Ack)).payload
        );
        let send =
            |repo: &mut CoreRepository, req| repo.handle(Envelope::new(Payload::Request(req)));
        assert_eq!(
            send(&mut repo, Request::Run).payload,
            Envelope::new(Payload::Response(Response::Ack)).payload
        );
        send(
            &mut repo,
            Request::SetTag {
                id: 1,
                value: Value::Bool(true),
            },
        );
        let env = send(&mut repo, Request::Poll);
        let Payload::Response(Response::Snapshot { tags, .. }) = env.payload else {
            panic!("esperado Snapshot, veio {env:?}");
        };
        assert_eq!(
            tags.iter().find(|t| t.id == 2).unwrap().value,
            Value::Bool(true)
        );
    }
}
