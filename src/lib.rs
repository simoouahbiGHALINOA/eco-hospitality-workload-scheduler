use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceType {
    RoomTurnover,
    GuestRequest,
    Housekeeping,
    BanquetSetup,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffMember {
    pub id: String,
    pub skills: BTreeSet<String>,
    pub shift_start: u32,
    pub shift_end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceTask {
    pub id: String,
    pub service: ServiceType,
    pub room_id: String,
    pub priority: u32,
    pub available_at: u32,
    pub deadline: u32,
    pub duration: u32,
    pub required_skills: BTreeSet<String>,
    pub resource: Option<String>,
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub task_id: String,
    pub service: ServiceType,
    pub room_id: String,
    pub staff_id: String,
    pub start: u32,
    pub end: u32,
    pub resource: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferredTask {
    pub task_id: String,
    pub reason: DeferredReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeferredReason {
    DependencyDeferred,
    NoQualifiedStaff,
    DeadlineOrConflict,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub assignments: Vec<Assignment>,
    pub deferred: Vec<DeferredTask>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    EmptyIdentifier,
    DuplicateTask(String),
    DuplicateStaffMember(String),
    InvalidDuration(String),
    InvalidDeadline(String),
    InvalidShift(String),
    DuplicateDependency(String),
    MissingDependency { task: String, dependency: String },
    DependencyCycle,
}

pub fn schedule_service(
    tasks: &[ServiceTask],
    staff: &[StaffMember],
) -> Result<Schedule, ScheduleError> {
    validate_tasks(tasks)?;
    validate_staff(staff)?;
    ensure_acyclic(tasks)?;

    let mut pending = tasks.iter().collect::<Vec<_>>();
    pending.sort_by(task_precedence);
    let mut assignments = Vec::<Assignment>::new();
    let mut deferred = Vec::<DeferredTask>::new();

    while !pending.is_empty() {
        let mut next = Vec::new();
        for task in pending {
            if task
                .depends_on
                .iter()
                .any(|dependency| deferred.iter().any(|item| item.task_id == *dependency))
            {
                deferred.push(DeferredTask {
                    task_id: task.id.clone(),
                    reason: DeferredReason::DependencyDeferred,
                });
                continue;
            }
            if !task
                .depends_on
                .iter()
                .all(|dependency| assignments.iter().any(|item| item.task_id == *dependency))
            {
                next.push(task);
                continue;
            }

            let qualified_staff = staff
                .iter()
                .filter(|member| task.required_skills.is_subset(&member.skills))
                .collect::<Vec<_>>();
            if qualified_staff.is_empty() {
                deferred.push(DeferredTask {
                    task_id: task.id.clone(),
                    reason: DeferredReason::NoQualifiedStaff,
                });
                continue;
            }

            let dependency_end = task
                .depends_on
                .iter()
                .filter_map(|dependency| {
                    assignments
                        .iter()
                        .find(|item| item.task_id == *dependency)
                        .map(|item| item.end)
                })
                .max()
                .unwrap_or(0);
            let candidate = qualified_staff
                .iter()
                .filter_map(|member| {
                    earliest_slot(task, member, dependency_end, &assignments).map(|(start, end)| {
                        Assignment {
                            task_id: task.id.clone(),
                            service: task.service,
                            room_id: task.room_id.clone(),
                            staff_id: member.id.clone(),
                            start,
                            end,
                            resource: task.resource.clone(),
                        }
                    })
                })
                .min_by(|left, right| {
                    left.start
                        .cmp(&right.start)
                        .then_with(|| left.staff_id.cmp(&right.staff_id))
                });

            if let Some(assignment) = candidate {
                assignments.push(assignment);
            } else {
                deferred.push(DeferredTask {
                    task_id: task.id.clone(),
                    reason: DeferredReason::DeadlineOrConflict,
                });
            }
        }
        pending = next;
    }

    assignments.sort_by(|left, right| {
        left.start
            .cmp(&right.start)
            .then_with(|| left.task_id.cmp(&right.task_id))
    });
    deferred.sort_by(|left, right| left.task_id.cmp(&right.task_id));
    Ok(Schedule {
        assignments,
        deferred,
    })
}

fn task_precedence(left: &&ServiceTask, right: &&ServiceTask) -> std::cmp::Ordering {
    right
        .priority
        .cmp(&left.priority)
        .then_with(|| left.deadline.cmp(&right.deadline))
        .then_with(|| left.available_at.cmp(&right.available_at))
        .then_with(|| left.id.cmp(&right.id))
}

fn earliest_slot(
    task: &ServiceTask,
    member: &StaffMember,
    dependency_end: u32,
    assigned: &[Assignment],
) -> Option<(u32, u32)> {
    let mut start = task
        .available_at
        .max(dependency_end)
        .max(member.shift_start);
    loop {
        let end = start.checked_add(task.duration)?;
        if end > task.deadline || end > member.shift_end {
            return None;
        }
        let next_conflict_end = assigned
            .iter()
            .filter(|assignment| {
                let same_staff = assignment.staff_id == member.id;
                let same_room = assignment.room_id == task.room_id;
                let same_resource = task.resource.is_some() && task.resource == assignment.resource;
                (same_staff || same_room || same_resource)
                    && start < assignment.end
                    && assignment.start < end
            })
            .map(|assignment| assignment.end)
            .min();
        if let Some(conflict_end) = next_conflict_end {
            start = conflict_end;
        } else {
            return Some((start, end));
        }
    }
}

fn validate_tasks(tasks: &[ServiceTask]) -> Result<BTreeMap<&str, &ServiceTask>, ScheduleError> {
    let mut by_id = BTreeMap::new();
    for task in tasks {
        if task.id.trim().is_empty() || task.room_id.trim().is_empty() {
            return Err(ScheduleError::EmptyIdentifier);
        }
        if by_id.insert(task.id.as_str(), task).is_some() {
            return Err(ScheduleError::DuplicateTask(task.id.clone()));
        }
        if task.duration == 0 {
            return Err(ScheduleError::InvalidDuration(task.id.clone()));
        }
        if task.available_at >= task.deadline {
            return Err(ScheduleError::InvalidDeadline(task.id.clone()));
        }
        if task
            .resource
            .as_ref()
            .is_some_and(|resource| resource.trim().is_empty())
        {
            return Err(ScheduleError::EmptyIdentifier);
        }
        let mut dependencies = BTreeSet::new();
        for dependency in &task.depends_on {
            if !dependencies.insert(dependency) {
                return Err(ScheduleError::DuplicateDependency(task.id.clone()));
            }
        }
    }
    for task in tasks {
        for dependency in &task.depends_on {
            if !by_id.contains_key(dependency.as_str()) {
                return Err(ScheduleError::MissingDependency {
                    task: task.id.clone(),
                    dependency: dependency.clone(),
                });
            }
        }
    }
    Ok(by_id)
}

fn validate_staff(staff: &[StaffMember]) -> Result<BTreeMap<&str, &StaffMember>, ScheduleError> {
    let mut by_id = BTreeMap::new();
    for member in staff {
        if member.id.trim().is_empty() {
            return Err(ScheduleError::EmptyIdentifier);
        }
        if by_id.insert(member.id.as_str(), member).is_some() {
            return Err(ScheduleError::DuplicateStaffMember(member.id.clone()));
        }
        if member.shift_start >= member.shift_end {
            return Err(ScheduleError::InvalidShift(member.id.clone()));
        }
    }
    Ok(by_id)
}

fn ensure_acyclic(tasks: &[ServiceTask]) -> Result<(), ScheduleError> {
    let mut indegree = tasks
        .iter()
        .map(|task| (task.id.as_str(), task.depends_on.len()))
        .collect::<BTreeMap<_, _>>();
    let mut dependents = BTreeMap::<&str, Vec<&str>>::new();
    for task in tasks {
        for dependency in &task.depends_on {
            dependents
                .entry(dependency.as_str())
                .or_default()
                .push(task.id.as_str());
        }
    }
    let mut ready = indegree
        .iter()
        .filter_map(|(id, degree)| (*degree == 0).then_some(*id))
        .collect::<BTreeSet<_>>();
    let mut visited = 0;
    while let Some(id) = ready.pop_first() {
        visited += 1;
        for dependent in dependents.get(id).into_iter().flatten() {
            let degree = indegree.get_mut(dependent).expect("dependent task exists");
            *degree -= 1;
            if *degree == 0 {
                ready.insert(dependent);
            }
        }
    }
    if visited == tasks.len() {
        Ok(())
    } else {
        Err(ScheduleError::DependencyCycle)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DeferredReason, ScheduleError, ServiceTask, ServiceType, StaffMember, schedule_service,
    };
    use std::collections::BTreeSet;

    fn staff(id: &str, skills: &[&str], start: u32, end: u32) -> StaffMember {
        StaffMember {
            id: id.into(),
            skills: skills.iter().map(|skill| (*skill).into()).collect(),
            shift_start: start,
            shift_end: end,
        }
    }

    fn task(id: &str, room_id: &str, skill: &str, duration: u32, deadline: u32) -> ServiceTask {
        ServiceTask {
            id: id.into(),
            service: ServiceType::RoomTurnover,
            room_id: room_id.into(),
            priority: 1,
            available_at: 0,
            deadline,
            duration,
            required_skills: BTreeSet::from([skill.into()]),
            resource: None,
            depends_on: Vec::new(),
        }
    }

    #[test]
    fn schedules_room_turnover_before_guest_ready_inspection() {
        let mut turnover = task("turnover-101", "room-101", "housekeeping", 3, 12);
        let mut inspection = task("inspect-101", "room-101", "supervisor", 1, 12);
        turnover.service = ServiceType::RoomTurnover;
        inspection.service = ServiceType::GuestRequest;
        inspection.depends_on.push("turnover-101".into());
        let schedule = schedule_service(
            &[inspection, turnover],
            &[
                staff("housekeeper", &["housekeeping"], 0, 12),
                staff("supervisor", &["supervisor"], 0, 12),
            ],
        )
        .expect("valid schedule");
        let turnover = schedule
            .assignments
            .iter()
            .find(|assignment| assignment.task_id == "turnover-101")
            .expect("turnover assignment");
        let inspection = schedule
            .assignments
            .iter()
            .find(|assignment| assignment.task_id == "inspect-101")
            .expect("inspection assignment");
        assert!(inspection.start >= turnover.end);
        assert!(schedule.deferred.is_empty());
    }

    #[test]
    fn avoids_room_equipment_and_staff_conflicts() {
        let mut first = task("turnover-101", "room-101", "housekeeping", 3, 12);
        first.resource = Some("cart-1".into());
        let mut second = task("turnover-102", "room-102", "housekeeping", 2, 12);
        second.resource = Some("cart-1".into());
        let schedule = schedule_service(
            &[first, second],
            &[
                staff("housekeeper-a", &["housekeeping"], 0, 12),
                staff("housekeeper-b", &["housekeeping"], 0, 12),
            ],
        )
        .expect("valid schedule");
        let first = &schedule.assignments[0];
        let second = &schedule.assignments[1];
        assert!(first.end <= second.start || second.end <= first.start);
    }

    #[test]
    fn defers_unqualified_staff_and_tasks_that_miss_checkout_deadlines() {
        let room_service = task("guest-request", "room-102", "room-service", 1, 8);
        let late_turnover = task("turnover-101", "room-101", "housekeeping", 5, 3);
        let schedule = schedule_service(
            &[room_service, late_turnover],
            &[staff("housekeeper", &["housekeeping"], 0, 10)],
        )
        .expect("valid input");
        assert!(schedule.assignments.is_empty());
        assert_eq!(
            schedule.deferred[0].reason,
            DeferredReason::NoQualifiedStaff
        );
        assert_eq!(
            schedule.deferred[1].reason,
            DeferredReason::DeadlineOrConflict
        );
    }

    #[test]
    fn rejects_missing_or_cyclic_service_dependencies() {
        let mut missing = task("inspect", "room-1", "supervisor", 1, 10);
        missing.depends_on.push("absent".into());
        assert!(matches!(
            schedule_service(&[missing], &[]),
            Err(ScheduleError::MissingDependency { .. })
        ));

        let mut first = task("a", "room-1", "housekeeping", 1, 10);
        let mut second = task("b", "room-2", "housekeeping", 1, 10);
        first.depends_on.push("b".into());
        second.depends_on.push("a".into());
        assert_eq!(
            schedule_service(&[first, second], &[]),
            Err(ScheduleError::DependencyCycle)
        );
    }
}
