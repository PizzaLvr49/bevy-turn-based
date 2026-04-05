use bevy::prelude::*;

pub struct FightPlugin;

impl Plugin for FightPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(health::handle_damage)
            .add_observer(poison::handle_poison)
            .add_observer(poison::apply_poison)
            .add_systems(Update, test_damage);
    }
}

#[derive(EntityEvent)]
pub struct ReceiveDamage {
    entity: Entity,
    payload: DamagePayload,
}

pub trait SideEffect: Send + Sync + 'static {
    fn trigger(&self, commands: &mut Commands);
}

impl<E: EntityEvent + Clone> SideEffect for E
where
    for<'a> E::Trigger<'a>: Default,
{
    fn trigger(&self, commands: &mut Commands) {
        commands.trigger(self.clone());
    }
}

pub struct DamagePayload {
    pub damage_amount: f32,
    pub damage_type: DamageType,
    pub effects: Vec<Box<dyn SideEffect>>,
}

pub enum DamageType {
    Physical,
    Magical,
}

mod health {
    use super::*;

    #[derive(Component)]
    pub struct PhysicalResistance(pub f32);

    #[derive(Component)]
    pub struct MagicalResistance(pub f32);

    #[derive(Component)]
    pub struct Health(f32);

    pub fn handle_damage(
        mut event: On<ReceiveDamage>,
        mut query: Query<(
            &mut health::Health,
            Option<&PhysicalResistance>,
            Option<&MagicalResistance>,
        )>,
        mut commands: Commands,
    ) {
        if let Ok((mut health, phys_resist, mag_resist)) = query.get_mut(event.entity) {
            let damage = match event.payload.damage_type {
                DamageType::Physical => {
                    let resist = phys_resist.map_or(0.0, |r| r.0);
                    event.payload.damage_amount * (1.0 - resist)
                }
                DamageType::Magical => {
                    let resist = mag_resist.map_or(0.0, |r| r.0);
                    event.payload.damage_amount * (1.0 - resist)
                }
            };

            health.0 -= damage;

            event.payload.effects.drain(..).for_each(|effect| {
                effect.trigger(&mut commands);
            });
        }
    }
}

pub fn test_damage(mut commands: Commands, query: Query<Entity, With<health::Health>>) {
    for entity in query {
        commands.trigger(ReceiveDamage {
            entity,
            payload: DamagePayload {
                damage_amount: 30.0,
                damage_type: DamageType::Physical,
                effects: vec![poison::ApplyPoison::boxed(entity, 3, 3.0)],
            },
        });
    }
}

#[derive(Event)]
pub struct TickEffects;

mod poison {
    use std::cmp::Ordering;

    use super::*;

    #[derive(Component, Debug)]
    pub struct Poison {
        pub ticks_left: u32,
        pub damage: f32,
    }

    #[derive(EntityEvent, Clone, Copy)]
    pub struct ApplyPoison {
        pub entity: Entity,
        pub ticks: u32,
        pub damage: f32,
    }

    impl ApplyPoison {
        pub fn boxed(entity: Entity, ticks: u32, damage: f32) -> Box<Self> {
            Box::new(Self {
                entity,
                ticks,
                damage,
            })
        }
    }

    pub fn apply_poison(
        poison: On<ApplyPoison>,
        mut query: Query<&mut Poison>,
        mut commands: Commands,
    ) {
        if let Ok(mut existing) = query.get_mut(poison.entity) {
            match poison.damage.partial_cmp(&existing.damage) {
                Some(Ordering::Greater) => {
                    existing.damage = poison.damage;
                    existing.ticks_left += poison.ticks;
                }
                Some(Ordering::Equal) => {
                    existing.ticks_left += poison.ticks;
                }
                _ => {}
            }
            info!("{:?}", existing);
        } else {
            commands.entity(poison.entity).insert(Poison {
                ticks_left: poison.ticks,
                damage: poison.damage,
            });
        }
    }

    pub fn handle_poison(
        _: On<TickEffects>,
        mut query: Query<(Entity, &mut Poison)>,
        mut commands: Commands,
    ) {
        for (entity, mut poison) in query.iter_mut() {
            commands.trigger(ReceiveDamage {
                entity,
                payload: DamagePayload {
                    damage_amount: poison.damage,
                    damage_type: DamageType::Magical,
                    effects: vec![],
                },
            });

            if poison.ticks_left > 0 {
                poison.ticks_left -= 1;
            }

            if poison.ticks_left == 0 {
                commands.entity(entity).remove::<Poison>();
            }
        }
    }
}
