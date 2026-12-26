# ORM/ODM architecture

Hertz model declarations -> metadata registry -> mapping/query planner -> unit of work -> hertz-db -> vendor driver. This package sits above hertz-db. Metadata remains storage-neutral. Relational joins and constraints must not be projected onto document stores without explicit backend capability support. Future modules: mapping, query, unit_of_work and migration.
