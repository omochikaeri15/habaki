use std::collections::VecDeque;

use crate::common::{calendar::{EPOCH, Now}, overrides::Areas, random::Stream};

use super::{Boosts, LOOKAHEAD, Run, catalog::{Kind, Tables}, kept};

const COLLAB_DAYS: i64 = 14;
const COLLAB_EVERY: i64 = 7;
const COLLAB_START: usize = 400;
const COLLAB_STEP: usize = 200;
const COLLAB_REST: usize = 5;

pub(super) struct CollabRun {
    pub(super) run: Run,
    pub(super) name: &'static str,
}

pub(super) fn rolled(catalog: &Tables, (now, local): (Now, Now), overrides: &Areas, boosts: Boosts) -> Vec<CollabRun> {
    if !kept(overrides.banners.as_deref(), local) || !kept(overrides.events.as_deref(), local) || !boosts.collabs {
        return Vec::new();
    }

    let names: Vec<&'static str> = collab_names(catalog).into_iter().filter(|name| boosts.collab(name)).collect();
    collab_runs(&names, now.day + LOOKAHEAD)
}

pub(super) fn collab_names(catalog: &Tables) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = catalog
        .banners
        .iter()
        .map(|banner| banner.kind)
        .chain(catalog.capsules.iter().map(|capsule| capsule.kind))
        .chain(catalog.logins.iter().map(|login| login.kind))
        .chain(catalog.bundles.iter().map(|bundle| bundle.kind))
        .filter_map(|kind| match kind {
            Kind::Collab(name) => Some(name),
            _ => None,
        })
        .chain(catalog.collabs.iter().map(|collab| collab.name))
        .collect();

    names.sort_unstable();
    names.dedup();
    names
}

fn collab_runs(names: &[&'static str], until: i64) -> Vec<CollabRun> {
    let mut stream = Stream::new("collab");
    let mut chance = COLLAB_START;
    let mut recent: VecDeque<&'static str> = VecDeque::new();
    let mut runs: Vec<CollabRun> = Vec::new();
    let mut day = EPOCH;

    while day <= until {
        if runs.last().is_none_or(|last| day >= last.run.end) {
            if stream.below(10_000) < chance {
                let eligible: Vec<&'static str> = names.iter().copied().filter(|name| !recent.contains(name)).collect();
                if let Some(&name) = eligible.get(stream.below(eligible.len())) {
                    runs.push(CollabRun { run: Run { start: day, end: day + COLLAB_DAYS }, name });
                    recent.push_back(name);
                    if recent.len() > COLLAB_REST {
                        recent.pop_front();
                    }
                }
                chance = COLLAB_START;
            } else {
                chance += COLLAB_STEP;
            }
        }
        day += COLLAB_EVERY;
    }

    runs
}

pub(super) fn collab_at(collabs: &[CollabRun], day: i64) -> Option<&CollabRun> {
    collabs.iter().find(|collab| collab.run.start <= day && day < collab.run.end)
}
