pub(crate) mod tbc_messages;
pub(crate) mod vanilla_messages;
pub(crate) mod wrath_messages;

use crate::error_printer::{
    incorrect_opcode_for_message, message_not_in_index, opcode_has_incorrect_name,
};
use crate::parser::types::objects::Objects;
use crate::parser::types::tags::ObjectTags;
use crate::parser::types::version::MajorWorldVersion;

#[derive(Debug, Clone, Copy, Ord, PartialOrd, Eq, PartialEq)]
pub enum MessageType {
    Cmsg,
    Smsg,
    Msg,
}

#[derive(Debug, Clone, Copy, Ord, PartialOrd, Eq, PartialEq)]
pub enum Reason {
    None,
    NotImplementedInAnyEmulator,
}

impl Reason {
    pub const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    pub const fn is_some(&self) -> bool {
        !self.is_none()
    }
}

impl MessageType {
    pub const fn wowm_str(&self) -> &'static str {
        match self {
            MessageType::Cmsg => "cmsg",
            MessageType::Smsg => "smsg",
            MessageType::Msg => "msg",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Data {
    pub name: &'static str,
    pub opcode: usize,
    pub definition: bool,
    pub tests: usize,
    pub reason: Reason,
}

impl Data {
    pub(crate) const fn new(name: &'static str, opcode: usize) -> Self {
        Self {
            name,
            opcode,
            definition: false,
            tests: 0,
            reason: Reason::None,
        }
    }

    const fn reason(&self) -> Option<&'static str> {
        Some(match self.reason {
            Reason::None => return None,
            Reason::NotImplementedInAnyEmulator => "Not implemented in any emulator yet",
        })
    }

    pub(crate) fn needs_work(&self) -> bool {
        !self.definition
    }
}

pub(crate) fn print_message_stats(o: &Objects, print_missing_tests_instead: bool) {
    let vanilla = {
        let version = MajorWorldVersion::Vanilla;
        (get_data_for(version, vanilla_messages::DATA, o), version)
    };
    let tbc = {
        let version = MajorWorldVersion::BurningCrusade;
        (get_data_for(version, tbc_messages::DATA, o), version)
    };
    let wrath = {
        let version = MajorWorldVersion::Wrath;
        (get_data_for(version, wrath_messages::DATA, o), version)
    };

    if std::env::var("WOWM_ONLY_PRINT_NAME_OF_SINGLE_MESSAGE").is_ok() {
        let message = if let Some(m) = vanilla.0.iter().find(|a| a.needs_work()) {
            (m, MajorWorldVersion::Vanilla)
        } else if let Some(m) = tbc.0.iter().find(|a| a.needs_work()) {
            (m, MajorWorldVersion::BurningCrusade)
        } else if let Some(m) = wrath.0.iter().find(|a| a.needs_work()) {
            (m, MajorWorldVersion::Wrath)
        } else {
            panic!("No messages that need work found")
        };
        print!(
            "{} {:#06X} {}",
            message.0.name,
            message.0.opcode,
            message.1.as_version_string()
        );
    } else {
        for (data, version) in [&vanilla, &tbc, &wrath] {
            if print_missing_tests_instead && version == &MajorWorldVersion::Vanilla {
                print_missing_tests(data, *version);
            } else {
                print_missing_definitions(data, *version);
            }
        }

        for (data, version) in [&vanilla, &tbc, &wrath] {
            stats_for(*version, data);
        }
    }
}

fn get_data_for(version: MajorWorldVersion, data: &[Data], o: &Objects) -> Vec<Data> {
    let tags = ObjectTags::new_with_version(version.into());

    let mut data = data.to_vec();
    for s in o.messages() {
        if !s.tags().fulfills_all(&tags) {
            continue;
        }

        if let Some(container) = data.iter_mut().find(|a| a.name == get_real_name(s.name())) {
            let opcode = s.opcode();
            if opcode as usize != container.opcode {
                incorrect_opcode_for_message(
                    container.name,
                    s.file_info(),
                    container.opcode,
                    opcode,
                );
            }
            assert_eq!(opcode as usize, container.opcode);

            container.definition = !s.tags().unimplemented();
            container.tests = s.tests(o).len();
        } else if let Some(message) = data.iter_mut().find(|a| a.opcode == s.opcode() as usize) {
            opcode_has_incorrect_name(
                &get_real_name(s.name()),
                message.name,
                s.file_info(),
                s.opcode() as usize,
                version,
            );
        } else {
            let opcode = s.opcode();
            message_not_in_index(
                &get_real_name(s.name()),
                s.file_info(),
                opcode as usize,
                version,
            );
        }
    }

    data
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct MessageStats {
    pub total: usize,
    pub implemented: usize,
    pub with_tests: usize,
}

impl MessageStats {
    fn new(data: &[Data]) -> Self {
        Self {
            total: data.len(),
            implemented: data.iter().filter(|a| a.definition).count(),
            with_tests: data.iter().filter(|a| a.tests > 0).count(),
        }
    }

    pub(crate) fn implemented_percentage(&self) -> f32 {
        percentage(self.implemented, self.total)
    }

    pub(crate) fn tests_percentage(&self) -> f32 {
        percentage(self.with_tests, self.total)
    }
}

fn percentage(amount: usize, total: usize) -> f32 {
    (amount as f32 / total as f32) * 100.0_f32
}

pub(crate) fn world_message_stats(o: &Objects) -> Vec<(MajorWorldVersion, MessageStats)> {
    [
        (MajorWorldVersion::Vanilla, vanilla_messages::DATA),
        (MajorWorldVersion::BurningCrusade, tbc_messages::DATA),
        (MajorWorldVersion::Wrath, wrath_messages::DATA),
    ]
    .into_iter()
    .map(|(version, data)| (version, MessageStats::new(&get_data_for(version, data, o))))
    .collect()
}

fn print_missing_definitions(data: &[Data], version: MajorWorldVersion) {
    if !data.iter().any(|a| a.needs_work()) {
        return;
    }

    println!(
        "{} Messages without definition:",
        version.as_version_string(),
    );

    for d in data {
        if d.needs_work() {
            println!("    {}: {}", d.name, d.reason().unwrap_or_default());
        }
    }

    println!();
}

fn print_missing_tests(data: &[Data], version: MajorWorldVersion) {
    if !data.iter().any(|a| a.tests == 0) {
        return;
    }

    println!(
        "{} Messages without definition:",
        version.as_version_string(),
    );

    for d in data {
        if d.tests == 0 {
            println!("    {}", d.name);
        }
    }

    println!();
}

fn stats_for(version: MajorWorldVersion, data: &[Data]) {
    let stats = MessageStats::new(data);
    let definition_sum = stats.implemented;
    let test_sum = stats.with_tests;
    let reason_sum = data
        .iter()
        .filter(|d| !d.definition && d.reason.is_some())
        .count();

    let version = version.as_version_string();
    if definition_sum == data.len() {
        println!(
            "{version} Messages with tests: {} / {} ({}%)",
            test_sum,
            data.len(),
            stats.tests_percentage()
        );
    } else {
        println!(
            "{version} Messages with definition: {definition_sum} / {} ({}%) ({} left, {reason_sum} without implementation excluded with reason)",
            data.len(),
            stats.implemented_percentage(),
            data.len() - (definition_sum + reason_sum),
        );
        println!(
            "    with tests: {} / {} ({}%)",
            test_sum,
            data.len(),
            stats.tests_percentage()
        );
    }
}

fn get_real_name(s: &str) -> String {
    s.replace("_Client", "").replace("_Server", "")
}
