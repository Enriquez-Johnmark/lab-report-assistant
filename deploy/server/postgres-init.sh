#!/bin/sh
# Runs once, when the database volume is first created: one role and one
# home database per demo. Roles may create databases because two demos
# reset by making a fresh database.
set -eu
psql -v ON_ERROR_STOP=1 -U postgres <<SQL
create role care_messages login createdb password '${CARE_MESSAGES_DB_PASSWORD}';
create database care_messages owner care_messages;
create role lab_reports login password '${LAB_REPORTS_DB_PASSWORD}';
create database lab_reports owner lab_reports;
create role care_reminders login password '${REMINDERS_DB_PASSWORD}';
create database care_reminders owner care_reminders;
create role record_access login createdb password '${RECORD_ACCESS_DB_PASSWORD}';
create database record_access owner record_access;
SQL
