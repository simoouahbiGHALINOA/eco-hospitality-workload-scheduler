use eco_hospitality_workload_scheduler::{ServiceTask, ServiceType, StaffMember, schedule_service};
use std::collections::BTreeSet;

fn main() {
    let tasks = [
        ServiceTask {
            id: "turnover-room-318".into(),
            service: ServiceType::RoomTurnover,
            room_id: "room-318".into(),
            priority: 10,
            available_at: 0,
            deadline: 180,
            duration: 35,
            required_skills: BTreeSet::from(["housekeeping".into()]),
            resource: Some("linen-cart-1".into()),
            depends_on: Vec::new(),
        },
        ServiceTask {
            id: "inspect-room-318".into(),
            service: ServiceType::Housekeeping,
            room_id: "room-318".into(),
            priority: 8,
            available_at: 0,
            deadline: 210,
            duration: 10,
            required_skills: BTreeSet::from(["supervision".into()]),
            resource: None,
            depends_on: vec!["turnover-room-318".into()],
        },
    ];
    let staff = [
        StaffMember {
            id: "housekeeper-14".into(),
            skills: BTreeSet::from(["housekeeping".into()]),
            shift_start: 0,
            shift_end: 480,
        },
        StaffMember {
            id: "floor-supervisor-3".into(),
            skills: BTreeSet::from(["supervision".into()]),
            shift_start: 0,
            shift_end: 480,
        },
    ];
    match schedule_service(&tasks, &staff) {
        Ok(schedule) => {
            for assignment in schedule.assignments {
                println!(
                    "{}: {} serves {} during {}–{}",
                    assignment.task_id,
                    assignment.staff_id,
                    assignment.room_id,
                    assignment.start,
                    assignment.end
                );
            }
            if !schedule.deferred.is_empty() {
                eprintln!("Deferred service: {:?}", schedule.deferred);
            }
        }
        Err(error) => {
            eprintln!("scheduling failed: {error:?}");
            std::process::exit(1);
        }
    }
}
