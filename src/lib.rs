use pgrx::{datum::DatumWithOid, prelude::*};

::pgrx::pg_module_magic!(name, version);

#[pg_extern]
fn pgeye_ping() -> &'static str {
    "pgeye :: Pong!"
}

/// Queries running for more than `$INTERVAL` time
const SLOW_QUERY: &str = "
SELECT pid,
        datname::text,
        substring(query, 0, 100) as query_short,
        query_start,
        current_timestamp - pg_stat_activity.query_start AS query_time,
        application_name,
        usename::text,
        client_addr::text,
        client_hostname,
        client_port,
        state,
        wait_event,
        wait_event_type,
        backend_type
FROM pg_stat_activity
WHERE
    (current_timestamp - pg_stat_activity.query_start) > $1::interval
  AND
    state <> 'idle';
";

#[pg_extern]
fn list_slow_queries(
    interval: &str,
) -> TableIterator<
    'static,
    (
        name!(pid, Option<i64>),
        name!(dbname, Option<String>),
        name!(query_short, Option<String>),
        name!(query_start, Option<TimestampWithTimeZone>),
        name!(query_time, Option<Interval>),
        name!(application_name, Option<String>),
        name!(username, Option<String>),
        name!(client_addr, Option<String>),
        name!(client_hostname, Option<String>),
        name!(client_port, Option<i64>),
        name!(state, Option<String>),
        name!(wait_event, Option<String>),
        name!(wait_event_type, Option<String>),
        name!(backend_type, Option<String>),
    ),
> {
    let rows = Spi::connect(|client| {
        let args = vec![DatumWithOid::from(interval)];
        client
            .select(SLOW_QUERY, None, &args)?
            .map(|row| {
                let pid: Option<i64> = row["pid"].value()?;
                let dbname: Option<String> = row["datname"].value()?;
                let query_short: Option<String> = row["query_short"].value()?;
                let query_start: Option<TimestampWithTimeZone> = row["query_start"].value()?;
                let query_time: Option<Interval> = row["query_time"].value()?;
                let application_name: Option<String> = row["application_name"].value()?;
                let username: Option<String> = row["usename"].value()?;
                let client_addr: Option<String> = row["client_addr"].value()?;
                let client_hostname: Option<String> = row["client_hostname"].value()?;
                let client_port: Option<i64> = row["client_port"].value()?;
                let state: Option<String> = row["state"].value()?;
                let wait_event: Option<String> = row["wait_event"].value()?;
                let wait_event_type: Option<String> = row["wait_event_type"].value()?;
                let backend_type: Option<String> = row["backend_type"].value()?;
                Ok((
                    pid,
                    dbname,
                    query_short,
                    query_start,
                    query_time,
                    application_name,
                    username,
                    client_addr,
                    client_hostname,
                    client_port,
                    state,
                    wait_event,
                    wait_event_type,
                    backend_type,
                ))
            })
            .collect::<spi::Result<Vec<_>>>()
    })
    .expect("SPI failed!");

    TableIterator::new(rows.into_iter())
}

/// Queries that are IDLE for more than 30 min
const IDLE_SESSIONS_QUERY: &str = "
SELECT pid, datname::text, application_name, client_addr::text, usename::text, query_start, state
FROM pg_stat_activity
WHERE pid <> pg_backend_pid()
   AND state in ('idle', 'idle in transaction', 'idle in transaction (aborted)', 'disabled') 
   AND state_change < current_timestamp - INTERVAL '30' MINUTE;
";

#[pg_extern]
fn list_idle_sessions() -> TableIterator<
    'static,
    (
        name!(pid, Option<i64>),
        name!(dbname, Option<String>),
        name!(application_name, Option<String>),
        name!(client_addr, Option<String>),
        name!(username, Option<String>),
        name!(query_start, Option<TimestampWithTimeZone>),
        name!(state, Option<String>),
    ),
> {
    let rows = Spi::connect(|client| {
        client
            .select(IDLE_SESSIONS_QUERY, None, &[])?
            .map(|row| {
                let pid: Option<i64> = row["pid"].value()?;
                let dbname: Option<String> = row["datname"].value()?;
                let application_name: Option<String> = row["application_name"].value()?;
                let client_addr: Option<String> = row["client_addr"].value()?;
                let username: Option<String> = row["usename"].value()?;
                let query_start: Option<TimestampWithTimeZone> = row["query_start"].value()?;
                let state: Option<String> = row["state"].value()?;
                Ok((
                    pid,
                    dbname,
                    application_name,
                    client_addr,
                    username,
                    query_start,
                    state,
                ))
            })
            .collect::<spi::Result<Vec<_>>>()
    })
    .expect("SPI failed!");

    TableIterator::new(rows.into_iter())
}

/*========= TESTS =========== */

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use pgrx::prelude::*;

    #[pg_test]
    fn test_pgeye_ping() {
        assert_eq!("pgeye :: Pong!", crate::pgeye_ping());
    }
}

/// This module is required by `cargo pgrx test` invocations.
/// It must be visible at the root of your extension crate.
#[cfg(test)]
pub mod pg_test {
    pub fn setup(_options: Vec<&str>) {
        // perform one-off initialization when the pg_test framework starts
    }

    #[must_use]
    pub fn postgresql_conf_options() -> Vec<&'static str> {
        // return any postgresql.conf settings that are required for your tests
        vec![]
    }
}
