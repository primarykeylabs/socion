use std::fmt;

/// Stable within one world. Unknown values are rejected by World::person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PersonId(u64);

impl PersonId {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }
}

pub(super) fn residents() -> [Person; DEMO_NAMES.len()] {
    std::array::from_fn(|index| Person {
        id: PersonId::new(index as u64 + 1),
        name: DEMO_NAMES[index],
    })
}

pub(super) const DEMO_NAMES: [&str; 50] = [
    "Emma", "Alex", "Sofia", "Amina", "Arman", "Avery", "Ayden", "Bianca", "Carmen", "Daria",
    "Diego", "Elias", "Eva", "Farah", "Gabriel", "Hana", "Hugo", "Imani", "Ines", "Ira", "Isaac",
    "Jade", "Jasper", "Jin", "Jonas", "Kian", "Lara", "Leo", "Lina", "Maya", "Mika", "Mina",
    "Nadia", "Nico", "Noah", "Nora", "Omar", "Pavel", "Rafi", "Rey", "Rina", "Rosa", "Samir",
    "Sara", "Tariq", "Tessa", "Theo", "Yara", "Yuki", "Zara",
];

/// A distinct resident of the demo world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Person {
    id: PersonId,
    name: &'static str,
}

impl Person {
    pub fn id(&self) -> PersonId {
        self.id
    }

    pub fn name(&self) -> &'static str {
        self.name
    }
}

impl fmt::Display for Person {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}
