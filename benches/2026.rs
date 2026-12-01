#![feature(test)]
#![feature(iter_next_chunk)]

extern crate test;

use anyhow::Result;
use aoc::{
    files::{Files, FilesType},
    tasks::{Task, TaskType},
};
use test::Bencher;

fn prepare(task_num: u8, task_type: TaskType) -> Result<(Task, String)> {
    let task = Task::new(task_num, task_type, 2025);
    let input = Files::from_env()?.get_input(FilesType::Task, &task)?;
    Ok((task, input))
}

#[bench]
fn day01_normal(b: &mut Bencher) -> Result<()> {
    let (t, input) = prepare(1, TaskType::Normal)?;
    b.iter(|| t.run(&input));
    Ok(())
}

#[bench]
fn day01_bonus(b: &mut Bencher) -> Result<()> {
    let (t, input) = prepare(1, TaskType::Bonus)?;
    b.iter(|| t.run(&input));
    Ok(())
}
