--
-- PostgreSQL database dump
--

\restrict CC8wbzDWFb0gb1Wff22EgZerkSXyTBo0gVFl9GkhAXuazdJilvuFRh9imkOidYC

-- Dumped from database version 16.14
-- Dumped by pg_dump version 17.12 (Debian 17.12-0+deb13u1)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Name: public; Type: SCHEMA; Schema: -; Owner: -
--

-- *not* creating schema, since initdb creates it


--
-- Name: SCHEMA public; Type: COMMENT; Schema: -; Owner: -
--

COMMENT ON SCHEMA public IS '';


SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: alembic_version; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.alembic_version (
    version_num character varying(32) NOT NULL
);


--
-- Name: audit_log; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.audit_log (
    id character varying(36) NOT NULL,
    config_id character varying(64),
    action character varying(50) NOT NULL,
    "user" character varying(100),
    details text,
    created_at timestamp without time zone
);


--
-- Name: cipp_defender_incident_state; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.cipp_defender_incident_state (
    id character varying(36) NOT NULL,
    config_id character varying(64) NOT NULL,
    tenant_key character varying(255) NOT NULL,
    incident_key character varying(255) NOT NULL,
    payload_hash character varying(64) NOT NULL,
    seen_alert_ids text NOT NULL,
    ticket_id integer,
    bundle_key character varying(32),
    first_seen_at timestamp without time zone NOT NULL,
    last_seen_at timestamp without time zone NOT NULL,
    last_changed_at timestamp without time zone NOT NULL
);


--
-- Name: customer_webhook; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.customer_webhook (
    id character varying(36) NOT NULL,
    name character varying(100) NOT NULL,
    comment text,
    config_id character varying(64) NOT NULL,
    company_id character varying(50) NOT NULL,
    target_url text NOT NULL,
    score_path character varying(200) NOT NULL,
    minimum_score double precision NOT NULL,
    bearer_token text,
    signing_secret text,
    is_enabled boolean NOT NULL,
    created_at timestamp without time zone NOT NULL,
    destination_generation integer DEFAULT 1 NOT NULL,
    additional_urls text,
    payload_format character varying(20) DEFAULT 'hookwise'::character varying NOT NULL,
    pagerduty_routing_key text,
    severity_path character varying(200) DEFAULT ''::character varying NOT NULL,
    minimum_severity character varying(20) DEFAULT 'high'::character varying NOT NULL,
    status_path character varying(200) DEFAULT ''::character varying NOT NULL
);


--
-- Name: customer_webhook_delivery; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.customer_webhook_delivery (
    id character varying(36) NOT NULL,
    webhook_id character varying(36) NOT NULL,
    log_id character varying(36),
    event_key character varying(64) NOT NULL,
    payload text NOT NULL,
    status character varying(20) NOT NULL,
    attempts integer NOT NULL,
    response_status integer,
    error_message character varying(255),
    next_attempt_at timestamp without time zone NOT NULL,
    created_at timestamp without time zone NOT NULL,
    completed_at timestamp without time zone,
    destination_generation integer DEFAULT 1 NOT NULL,
    target_index integer DEFAULT 0 NOT NULL
);


--
-- Name: delivery_outbox; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.delivery_outbox (
    id character varying(36) NOT NULL,
    log_id character varying(36) NOT NULL,
    task_name character varying(100) NOT NULL,
    arguments text NOT NULL,
    status character varying(30) NOT NULL,
    attempts integer NOT NULL,
    last_error text,
    created_at timestamp without time zone NOT NULL,
    dispatched_at timestamp without time zone
);


--
-- Name: endpoint_tag; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.endpoint_tag (
    id character varying(36) NOT NULL,
    name character varying(64) NOT NULL,
    created_at timestamp without time zone NOT NULL
);


--
-- Name: endpoint_tag_association; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.endpoint_tag_association (
    config_id character varying(64) NOT NULL,
    tag_id character varying(36) NOT NULL
);


--
-- Name: event_annotation; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.event_annotation (
    id character varying(36) NOT NULL,
    user_id character varying(36) NOT NULL,
    log_id character varying(36) NOT NULL,
    text text NOT NULL,
    is_pinned boolean DEFAULT false NOT NULL,
    created_at timestamp without time zone NOT NULL,
    updated_at timestamp without time zone NOT NULL
);


--
-- Name: global_mapping; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.global_mapping (
    id character varying(36) NOT NULL,
    tenant_value character varying(255) NOT NULL,
    company_id character varying(50) NOT NULL,
    description character varying(255),
    created_at timestamp without time zone,
    updated_at timestamp without time zone,
    mapping_group_id character varying(36)
);


--
-- Name: rbac_meta; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.rbac_meta (
    id integer NOT NULL,
    permissions_epoch integer NOT NULL
);


--
-- Name: rbac_meta_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.rbac_meta_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: rbac_meta_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.rbac_meta_id_seq OWNED BY public.rbac_meta.id;


--
-- Name: rbac_role; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.rbac_role (
    id character varying(36) NOT NULL,
    key character varying(50) NOT NULL,
    name character varying(100) NOT NULL,
    description character varying(255),
    is_builtin boolean NOT NULL,
    created_at timestamp without time zone
);


--
-- Name: rbac_role_permission; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.rbac_role_permission (
    role_id character varying(36) NOT NULL,
    permission character varying(64) NOT NULL
);


--
-- Name: rbac_user_role; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.rbac_user_role (
    user_id character varying(36) NOT NULL,
    role_id character varying(36) NOT NULL,
    granted_at timestamp without time zone,
    granted_by character varying(100)
);


--
-- Name: saved_history_search; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.saved_history_search (
    id character varying(36) NOT NULL,
    user_id character varying(36) NOT NULL,
    name character varying(100) NOT NULL,
    filters text DEFAULT '{}'::text NOT NULL,
    created_at timestamp without time zone NOT NULL,
    updated_at timestamp without time zone NOT NULL
);


--
-- Name: ticket_operation; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ticket_operation (
    id character varying(36) NOT NULL,
    log_id character varying(36) NOT NULL,
    operation character varying(30) NOT NULL,
    status character varying(30) NOT NULL,
    ticket_id integer,
    created_at timestamp without time zone NOT NULL,
    completed_at timestamp without time zone
);


--
-- Name: user; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public."user" (
    id character varying(36) NOT NULL,
    username character varying(100) NOT NULL,
    password_hash character varying(256) NOT NULL,
    otp_secret character varying(256),
    is_2fa_enabled boolean DEFAULT false NOT NULL,
    role character varying(20),
    created_at timestamp without time zone,
    auth_source character varying(16),
    entra_tid character varying(64),
    entra_oid character varying(64),
    upn character varying(255),
    is_active boolean,
    last_login_at timestamp without time zone,
    entra_role character varying(50),
    entra_role_synced_at timestamp without time zone,
    is_override_active boolean DEFAULT false NOT NULL,
    override_role character varying(50)
);


--
-- Name: user_preference; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.user_preference (
    id character varying(36) NOT NULL,
    user_id character varying(36) NOT NULL,
    dashboard_layout text,
    hidden_kpis text,
    dashboard_compact_mode boolean DEFAULT false NOT NULL,
    dashboard_refresh_interval integer DEFAULT 30 NOT NULL,
    timezone character varying(64),
    activity_buffer_size integer DEFAULT 200 NOT NULL,
    browser_notifications_enabled boolean DEFAULT false NOT NULL,
    sound_notifications_enabled boolean DEFAULT false NOT NULL,
    created_at timestamp without time zone NOT NULL,
    updated_at timestamp without time zone NOT NULL
);


--
-- Name: webhook_config; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.webhook_config (
    id character varying(64) NOT NULL,
    name character varying(100) NOT NULL,
    bearer_token character varying(512) NOT NULL,
    customer_id_default character varying(50),
    board character varying(100),
    status character varying(100),
    ticket_type character varying(100),
    subtype character varying(100),
    item character varying(100),
    priority character varying(100),
    trigger_field character varying(100),
    open_value character varying(50),
    close_value character varying(50),
    ticket_prefix character varying(100),
    json_mapping text,
    routing_rules text,
    maintenance_windows text,
    trusted_ips text,
    last_rotated_at timestamp without time zone,
    created_at timestamp without time zone,
    last_seen_at timestamp without time zone,
    is_enabled boolean DEFAULT true NOT NULL,
    is_pinned boolean DEFAULT false NOT NULL,
    description_template text,
    hmac_secret character varying(256),
    is_draft boolean DEFAULT false NOT NULL,
    display_order integer DEFAULT 0,
    ai_prompt_template text,
    ai_rca_enabled boolean DEFAULT false NOT NULL,
    bearer_auth_enabled boolean DEFAULT true NOT NULL,
    global_routing_enabled boolean DEFAULT true NOT NULL,
    config_health_status character varying(20) DEFAULT 'OK'::character varying,
    config_health_message character varying(255),
    last_ip character varying(45),
    close_status character varying(100),
    summary_remove_strings character varying(500),
    timeout_alerts_enabled boolean DEFAULT false NOT NULL,
    timeout_hours integer DEFAULT 24 NOT NULL,
    timeout_ticket_id integer,
    last_stale_alert_at timestamp without time zone,
    bearer_token_last4 character varying(4),
    rate_limit_per_minute integer DEFAULT 60 NOT NULL,
    retry_enabled boolean DEFAULT true NOT NULL,
    retry_max_attempts integer DEFAULT 5 NOT NULL,
    retry_base_delay_seconds integer DEFAULT 1 NOT NULL,
    retry_max_delay_seconds integer DEFAULT 300 NOT NULL,
    allow_unauthenticated boolean DEFAULT false NOT NULL,
    archived_at timestamp with time zone,
    notify_failure_threshold integer,
    notify_window_minutes integer DEFAULT 60 NOT NULL,
    last_threshold_alert_at timestamp with time zone,
    auto_link_configuration_enabled boolean DEFAULT false NOT NULL,
    stale_checked_at timestamp with time zone,
    stale_check_result character varying(32),
    stale_check_error text,
    connectwise_delivery_enabled boolean DEFAULT true NOT NULL,
    forwarding_enabled boolean DEFAULT true NOT NULL,
    CONSTRAINT webhook_config_timeout_hours_check CHECK ((timeout_hours >= 0))
);


--
-- Name: webhook_log; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.webhook_log (
    id character varying(36) NOT NULL,
    config_id character varying(64) NOT NULL,
    request_id character varying(100) NOT NULL,
    payload text NOT NULL,
    status character varying(50) NOT NULL,
    error_message text,
    ticket_id integer,
    created_at timestamp without time zone,
    action character varying(50),
    headers text,
    matched_rule text,
    processing_time double precision,
    source_ip character varying(50),
    retry_count integer DEFAULT 0,
    correlation_id character varying(100),
    received_at timestamp without time zone,
    queued_at timestamp without time zone,
    processing_started_at timestamp without time zone,
    connectwise_started_at timestamp without time zone,
    connectwise_responded_at timestamp without time zone,
    completed_at timestamp without time zone,
    connectwise_duration_ms integer,
    error_type character varying(100),
    error_chain text,
    replay_of_log_id character varying(36),
    retry_exhausted_at timestamp without time zone,
    configuration_link_status character varying(32),
    configuration_id integer
);


--
-- Name: webhook_retry_attempt; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.webhook_retry_attempt (
    id character varying(36) NOT NULL,
    log_id character varying(36) NOT NULL,
    attempt_number integer NOT NULL,
    scheduled_at timestamp without time zone NOT NULL,
    started_at timestamp without time zone,
    completed_at timestamp without time zone,
    retry_interval_seconds double precision,
    status character varying(30) NOT NULL,
    error_message text
);


--
-- Name: rbac_meta id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.rbac_meta ALTER COLUMN id SET DEFAULT nextval('public.rbac_meta_id_seq'::regclass);


--
-- Data for Name: alembic_version; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.alembic_version (version_num) FROM stdin;
c7e9f1a3b5d7
\.


--
-- Data for Name: audit_log; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.audit_log (id, config_id, action, "user", details, created_at) FROM stdin;
36d4d176-4d90-482a-a89e-242cf52714e0	cfg-alpha-0000000000000000000000000000000000000000000000000001	create	\N	fixture audit 0 <b>	2026-11-30 02:23:33.875499
3e61e3e7-2603-41df-a249-08f029e0481b	\N	update	admin	fixture audit 1 <b>	2026-11-30 02:22:33.875499
8d522cd2-fc57-4713-982a-2f6102f6af1c	cfg-alpha-0000000000000000000000000000000000000000000000000001	delete	admin	fixture audit 2 <b>	2026-11-30 02:21:33.875499
0b36d926-42e8-4e36-910d-a13954feb87c	\N	rotate_token	admin	fixture audit 3 <b>	2026-11-30 02:20:33.875499
9a6f8040-2efd-4554-81e5-16e2cc2484fd	\N	login	admin	User admin logged in	2026-12-01 02:23:36.722754
01659a9c-4a23-4a55-9489-2a911251e975	\N	login	operator	User operator logged in	2026-12-01 02:23:36.877634
854e4b48-7f9f-467c-b13b-a97b0c78c273	\N	login	viewer	User viewer logged in	2026-12-01 02:23:37.014473
\.


--
-- Data for Name: cipp_defender_incident_state; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.cipp_defender_incident_state (id, config_id, tenant_key, incident_key, payload_hash, seen_alert_ids, ticket_id, bundle_key, first_seen_at, last_seen_at, last_changed_at) FROM stdin;
\.


--
-- Data for Name: customer_webhook; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.customer_webhook (id, name, comment, config_id, company_id, target_url, score_path, minimum_score, bearer_token, signing_secret, is_enabled, created_at, destination_generation, additional_urls, payload_format, pagerduty_routing_key, severity_path, minimum_severity, status_path) FROM stdin;
6e23d216-b942-4f87-8d32-3e907d3c112c	Charlie SOC	\N	cfg-ep-charlie-0000000000000000000000000000000000000000000000003	ACME	gAAAAABrDi-mTr9TCe8AXe6nH0G5tSqauwIv2V4ZRITmRPlTBlg0BJy42yD9Gm5wHN1hAFtPZKkNBIg-vKTBbU9mMnRkb8pRnJD1Wnp-Jwc1tiIamh6WSlY=	$.score	5	\N	\N	t	2026-12-01 02:23:34.072264	1	\N	hookwise	\N	$.severity	high	
cwh-bravo-0001	Bravo forward	\N	cfg-bravo-0000000000000000000000000000000000000000000000000002	ACME	gAAAAABrDi-mJPe1fxz5s5OzgLKaBGTbRB3tzFoQZ-dPKkHvgI5bvDNQ8GdwJ99nzvAQgJM6Mmsoag_RfhUjurXfEeXLJat_vIC16wKwTyv9KgR2QWkE6uEOhJi0vmLqSUtPYeP-yA5h	$.score	5	gAAAAABrDi-myNev-90JriKmlUrxRCH8vtEdGTrzau5MdzEECjoKLfNN745UM-OFCXYCeox7rOywQWXZLc0wMV72pIo1cHVeGg==	\N	t	2026-12-01 02:23:34.132613	1	\N	hookwise	\N		high	
00000000-0000-4000-8000-000000000601	ACME on-call	Bereitschaft <Team A>	cfg-alpha-0000000000000000000000000000000000000000000000000001	ACME	gAAAAABrDi-mW8NSKmYAn-SoUj1_5aN3sdXl_h75FUrY_9wkXm1YQKqK345GUHA8m5Xf5LZQMvqza4UwdyeRJhCSPKg2KGA_X4_H3ysdWM_e39W7IW00aqg=		0	gAAAAABrDi-mo2u-hYGdcp_5WOrAJyYHH0we3IAOd_fESzjK5f6kujFfQmJgH0nLbHwELSzXetczNNb5KNArH-ZAuMOHzbmRiA==	gAAAAABrDi-m799fhcWhHCC23uq9Era0A2SrG6ighnVvR9G7SZwsa26nRvIm6zqxPaEzfWa2AN8aCMCMO283LnXEwSzo1bVTLmhvC_jbrBwZh3hfaqvW798=	t	2026-11-27 02:23:33.875499	1	gAAAAABrDi-mNpr-QBuw9VtbBM7zKFaMG3or-iD_N0u0KPSnL7hSK8m8WXr7_uETwxgssVRWZz6ue94mclfFuLtatm70oldO6m7FUW3BB9y6ofYCjhC8gYbf8jTJzC4v5wzcZ5Rj_-PP	hookwise	\N	$.Results[*].Severity	high	
00000000-0000-4000-8000-000000000602	ACME paused	\N	cfg-alpha-0000000000000000000000000000000000000000000000000001	ACME	gAAAAABrDi-mb5HsBdgtjSoOhcnUUI2l0F-XebCaTeAVFnyBFK3L5U-4UYJPhII47N3lgqIFzbHVHzA-ovPszrLZrwydF2_vocoiPSU8o4096AdmuDi4lM8=		0	\N	\N	f	2026-11-28 02:23:33.875499	1	\N	hookwise	\N		high	
00000000-0000-4000-8000-000000000603	ACME PagerDuty	\N	cfg-alpha-0000000000000000000000000000000000000000000000000001	ACME	gAAAAABrDi-mrw7-tmSt8OjGWb6xOKWUnUPWdV-qSpG5cLz_LCxRzccpvSVZtJZ8dntK2whm-zc81Ky_PpyaoHrOAgipJQavnbC6-DdoHsiyYpxAx_TbQTRQ5riodJMNu2Z-HMLSJcXX	$.Results[*].Score	50	\N	\N	t	2026-11-29 02:23:33.875499	3	\N	pagerduty	gAAAAABrDi-mKoCamqP-AnAhg75S2zAOAKal4VjsannX8cn9XbTNlq_8XJtUUgnrEf288zzC1qiPOORdn26NcHBP0Y7-nlQ_R2r6rN2mfCdJl7yzNtRNUydYX_SwOqyTg1vSntBNItaJ		high	$.Results[*].Status
00000000-0000-4000-8000-000000000604	Bravo relay	\N	cfg-bravo-0000000000000000000000000000000000000000000000000002	BRAVO	gAAAAABrDi-mph54N8Q_wNQsWWRoICHV1C4g9MS8TfajHpmWLKyu8VVTBcuAmr0_OtmsXRSS6OYQHiI_lOydf1pzddwHw5H4jQrvTB_xuHnDs0dpK-T_wOk=		0	\N	\N	t	2026-11-30 02:23:33.875499	1	\N	hookwise	\N		high	
\.


--
-- Data for Name: customer_webhook_delivery; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.customer_webhook_delivery (id, webhook_id, log_id, event_key, payload, status, attempts, response_status, error_message, next_attempt_at, created_at, completed_at, destination_generation, target_index) FROM stdin;
47ee8e39-77da-480a-ba58-1ca2f4f22c96	00000000-0000-4000-8000-000000000601	\N	seed-000	{"event": "hookwise.customer_alert", "n": 0}	pending	0	\N	\N	2026-12-01 02:23:33.875499	2026-12-01 02:23:32.875499	\N	1	0
e91b5f9b-ba5c-44e7-b483-eb6ea5dd61d5	00000000-0000-4000-8000-000000000601	\N	seed-001	{"event": "hookwise.customer_alert", "n": 1}	sending	1	\N	\N	2026-12-01 02:22:33.875499	2026-12-01 02:22:32.875499	\N	1	1
89b7f40a-f075-4bb7-9500-6c6cd0ab2358	00000000-0000-4000-8000-000000000601	\N	seed-002	{}	delivered	2	200	\N	2026-12-01 02:21:33.875499	2026-12-01 02:21:32.875499	2026-12-01 02:21:33.875499	1	0
ec375cf0-188e-4c5d-8398-3564a6c8295f	00000000-0000-4000-8000-000000000601	\N	seed-003	{}	failed	3	500	Empfänger antwortete mit HTTP 500.	2026-12-01 02:20:33.875499	2026-12-01 02:20:32.875499	2026-12-01 02:20:33.875499	1	1
5bbab076-9214-4624-a3e9-5d186fce9af7	00000000-0000-4000-8000-000000000601	\N	seed-004	{}	cancelled	4	\N	\N	2026-12-01 02:19:33.875499	2026-12-01 02:19:32.875499	2026-12-01 02:19:33.875499	1	0
4fcd25e2-4baa-4910-a95c-ff8c120eff41	00000000-0000-4000-8000-000000000601	\N	seed-005	{"event": "hookwise.customer_alert", "n": 5}	pending	5	\N	\N	2026-12-01 02:18:33.875499	2026-12-01 02:18:32.875499	\N	1	1
cc79fd35-f9b2-485e-999b-d8c9d1f21ec4	00000000-0000-4000-8000-000000000601	\N	seed-006	{"event": "hookwise.customer_alert", "n": 6}	sending	0	\N	\N	2026-12-01 02:17:33.875499	2026-12-01 02:17:32.875499	\N	1	0
1d1ca894-76c0-49e0-bace-0f85fc1171d6	00000000-0000-4000-8000-000000000601	\N	seed-007	{}	delivered	1	200	\N	2026-12-01 02:16:33.875499	2026-12-01 02:16:32.875499	2026-12-01 02:16:33.875499	1	1
8cdfd1d0-96c1-459e-a3e4-b2187e60b08b	00000000-0000-4000-8000-000000000601	\N	seed-008	{}	failed	2	500	Empfänger antwortete mit HTTP 500.	2026-12-01 02:15:33.875499	2026-12-01 02:15:32.875499	2026-12-01 02:15:33.875499	1	0
452928fb-fd4d-40ae-a482-c36e6949d6c0	00000000-0000-4000-8000-000000000601	\N	seed-009	{}	cancelled	3	\N	\N	2026-12-01 02:14:33.875499	2026-12-01 02:14:32.875499	2026-12-01 02:14:33.875499	1	1
6c8a5b34-3b8d-4296-90b3-376f18796bb1	00000000-0000-4000-8000-000000000601	\N	seed-010	{"event": "hookwise.customer_alert", "n": 10}	pending	4	\N	\N	2026-12-01 02:13:33.875499	2026-12-01 02:13:32.875499	\N	1	0
136560b8-5827-46a7-9336-8975b0a7ccea	00000000-0000-4000-8000-000000000601	\N	seed-011	{"event": "hookwise.customer_alert", "n": 11}	sending	5	\N	\N	2026-12-01 02:12:33.875499	2026-12-01 02:12:32.875499	\N	1	1
1d29e7d0-2efe-459e-8e8b-7061357d24a3	00000000-0000-4000-8000-000000000601	\N	seed-012	{}	delivered	0	200	\N	2026-12-01 02:11:33.875499	2026-12-01 02:11:32.875499	2026-12-01 02:11:33.875499	1	0
1882a436-4175-4943-a1a9-7d5fe4b8cddd	00000000-0000-4000-8000-000000000601	\N	seed-013	{}	failed	1	500	Empfänger antwortete mit HTTP 500.	2026-12-01 02:10:33.875499	2026-12-01 02:10:32.875499	2026-12-01 02:10:33.875499	1	1
a3f734c7-a3b2-4ab9-b365-3bcc5d2e5f68	00000000-0000-4000-8000-000000000601	\N	seed-014	{}	cancelled	2	\N	\N	2026-12-01 02:09:33.875499	2026-12-01 02:09:32.875499	2026-12-01 02:09:33.875499	1	0
9f63f902-5f40-4b7f-b444-839948b6dbf0	00000000-0000-4000-8000-000000000601	\N	seed-015	{"event": "hookwise.customer_alert", "n": 15}	pending	3	\N	\N	2026-12-01 02:08:33.875499	2026-12-01 02:08:32.875499	\N	1	1
10b5cced-d96c-4368-a44a-6e8cc284ed46	00000000-0000-4000-8000-000000000601	\N	seed-016	{"event": "hookwise.customer_alert", "n": 16}	sending	4	\N	\N	2026-12-01 02:07:33.875499	2026-12-01 02:07:32.875499	\N	1	0
362c1d64-c2db-4e0f-b464-07cf630126cf	00000000-0000-4000-8000-000000000601	\N	seed-017	{}	delivered	5	200	\N	2026-12-01 02:06:33.875499	2026-12-01 02:06:32.875499	2026-12-01 02:06:33.875499	1	1
c30b7926-8a34-4385-bcbb-16550a26e950	00000000-0000-4000-8000-000000000601	\N	seed-018	{}	failed	0	500	Empfänger antwortete mit HTTP 500.	2026-12-01 02:05:33.875499	2026-12-01 02:05:32.875499	2026-12-01 02:05:33.875499	1	0
066fbe7b-ce1d-4d9a-a633-321234a57fd2	00000000-0000-4000-8000-000000000601	\N	seed-019	{}	cancelled	1	\N	\N	2026-12-01 02:04:33.875499	2026-12-01 02:04:32.875499	2026-12-01 02:04:33.875499	1	1
3ccc3c5b-054b-4671-850f-4512d82eefd5	00000000-0000-4000-8000-000000000601	\N	seed-020	{"event": "hookwise.customer_alert", "n": 20}	pending	2	\N	\N	2026-12-01 02:03:33.875499	2026-12-01 02:03:32.875499	\N	1	0
20259a4f-76fd-4d55-99e4-8028c61e6253	00000000-0000-4000-8000-000000000601	\N	seed-021	{"event": "hookwise.customer_alert", "n": 21}	sending	3	\N	\N	2026-12-01 02:02:33.875499	2026-12-01 02:02:32.875499	\N	1	1
317771be-92fb-4736-88b6-63dd363f2c91	00000000-0000-4000-8000-000000000601	\N	seed-022	{}	delivered	4	200	\N	2026-12-01 02:01:33.875499	2026-12-01 02:01:32.875499	2026-12-01 02:01:33.875499	1	0
d970ce14-3a83-4f81-8c6b-dccd63e7e44a	00000000-0000-4000-8000-000000000601	\N	seed-023	{}	failed	5	500	Empfänger antwortete mit HTTP 500.	2026-12-01 02:00:33.875499	2026-12-01 02:00:32.875499	2026-12-01 02:00:33.875499	1	1
7d5e1df4-0a17-4847-b076-9427c089fde8	00000000-0000-4000-8000-000000000601	\N	seed-024	{}	cancelled	0	\N	\N	2026-12-01 01:59:33.875499	2026-12-01 01:59:32.875499	2026-12-01 01:59:33.875499	1	0
d0db6b74-0f18-4ce9-b359-0f2266ad8885	00000000-0000-4000-8000-000000000601	\N	seed-025	{"event": "hookwise.customer_alert", "n": 25}	pending	1	\N	\N	2026-12-01 01:58:33.875499	2026-12-01 01:58:32.875499	\N	1	1
2b9cea2e-a2a7-4de3-9090-5f83dc8bcb28	00000000-0000-4000-8000-000000000601	\N	seed-026	{"event": "hookwise.customer_alert", "n": 26}	sending	2	\N	\N	2026-12-01 01:57:33.875499	2026-12-01 01:57:32.875499	\N	1	0
b77c5219-d4fc-4fc6-a675-3c428e06b8bb	00000000-0000-4000-8000-000000000601	\N	seed-027	{}	delivered	3	200	\N	2026-12-01 01:56:33.875499	2026-12-01 01:56:32.875499	2026-12-01 01:56:33.875499	1	1
19d52583-16ac-4ccb-86f1-872848db9945	00000000-0000-4000-8000-000000000601	\N	seed-028	{}	failed	4	500	Empfänger antwortete mit HTTP 500.	2026-12-01 01:55:33.875499	2026-12-01 01:55:32.875499	2026-12-01 01:55:33.875499	1	0
751e21c6-5b90-4ccc-84bc-b8110bf42693	00000000-0000-4000-8000-000000000601	\N	seed-029	{}	cancelled	5	\N	\N	2026-12-01 01:54:33.875499	2026-12-01 01:54:32.875499	2026-12-01 01:54:33.875499	1	1
cea0f5ed-4970-4256-8b4f-99453a5702c8	00000000-0000-4000-8000-000000000601	\N	seed-030	{"event": "hookwise.customer_alert", "n": 30}	pending	0	\N	\N	2026-12-01 01:53:33.875499	2026-12-01 01:53:32.875499	\N	1	0
942d7aaf-84a0-4842-96ef-47d12112c110	00000000-0000-4000-8000-000000000601	\N	seed-031	{"event": "hookwise.customer_alert", "n": 31}	sending	1	\N	\N	2026-12-01 01:52:33.875499	2026-12-01 01:52:32.875499	\N	1	1
a03496a1-43ef-4bc1-b22e-2e573363e37d	00000000-0000-4000-8000-000000000601	\N	seed-032	{}	delivered	2	200	\N	2026-12-01 01:51:33.875499	2026-12-01 01:51:32.875499	2026-12-01 01:51:33.875499	1	0
f3b19ef3-3ea9-4a5d-9add-fc3caf56519f	00000000-0000-4000-8000-000000000601	\N	seed-033	{}	failed	3	500	Empfänger antwortete mit HTTP 500.	2026-12-01 01:50:33.875499	2026-12-01 01:50:32.875499	2026-12-01 01:50:33.875499	1	1
824def5f-df34-44f1-99bb-eb00025ca469	00000000-0000-4000-8000-000000000601	\N	seed-034	{}	cancelled	4	\N	\N	2026-12-01 01:49:33.875499	2026-12-01 01:49:32.875499	2026-12-01 01:49:33.875499	1	0
c9217638-13a8-4aaf-9bb4-830dc50c3125	00000000-0000-4000-8000-000000000601	\N	seed-035	{"event": "hookwise.customer_alert", "n": 35}	pending	5	\N	\N	2026-12-01 01:48:33.875499	2026-12-01 01:48:32.875499	\N	1	1
c0c99bd4-9f45-4ba0-840c-de230773253d	00000000-0000-4000-8000-000000000601	\N	seed-036	{"event": "hookwise.customer_alert", "n": 36}	sending	0	\N	\N	2026-12-01 01:47:33.875499	2026-12-01 01:47:32.875499	\N	1	0
61a7586c-1b74-4d2f-85ff-b2f4760ed87c	00000000-0000-4000-8000-000000000601	\N	seed-037	{}	delivered	1	200	\N	2026-12-01 01:46:33.875499	2026-12-01 01:46:32.875499	2026-12-01 01:46:33.875499	1	1
60ff5c18-23e2-4238-9afc-53f0f066089a	00000000-0000-4000-8000-000000000601	\N	seed-038	{}	failed	2	500	Empfänger antwortete mit HTTP 500.	2026-12-01 01:45:33.875499	2026-12-01 01:45:32.875499	2026-12-01 01:45:33.875499	1	0
1ddf8748-e645-46db-93f4-ae764d57f573	00000000-0000-4000-8000-000000000601	\N	seed-039	{}	cancelled	3	\N	\N	2026-12-01 01:44:33.875499	2026-12-01 01:44:32.875499	2026-12-01 01:44:33.875499	1	1
873c02fc-ddb4-414f-b1dd-beaa5ab28646	00000000-0000-4000-8000-000000000601	\N	seed-040	{"event": "hookwise.customer_alert", "n": 40}	pending	4	\N	\N	2026-12-01 01:43:33.875499	2026-12-01 01:43:32.875499	\N	1	0
a6546137-2d68-4321-a279-d7d3480acd66	00000000-0000-4000-8000-000000000601	\N	seed-041	{"event": "hookwise.customer_alert", "n": 41}	sending	5	\N	\N	2026-12-01 01:42:33.875499	2026-12-01 01:42:32.875499	\N	1	1
5ad12383-f14f-4ed9-9922-d0e86591443d	00000000-0000-4000-8000-000000000601	\N	seed-042	{}	delivered	0	200	\N	2026-12-01 01:41:33.875499	2026-12-01 01:41:32.875499	2026-12-01 01:41:33.875499	1	0
68daaae5-ca02-4b25-8a61-aa983c2766cd	00000000-0000-4000-8000-000000000601	\N	seed-043	{}	failed	1	500	Empfänger antwortete mit HTTP 500.	2026-12-01 01:40:33.875499	2026-12-01 01:40:32.875499	2026-12-01 01:40:33.875499	1	1
00c15f5f-b56c-4f88-a9bd-316185787b68	00000000-0000-4000-8000-000000000601	\N	seed-044	{}	cancelled	2	\N	\N	2026-12-01 01:39:33.875499	2026-12-01 01:39:32.875499	2026-12-01 01:39:33.875499	1	0
f36e7cd5-c32b-4b9e-8ecd-7e5300009a10	00000000-0000-4000-8000-000000000601	\N	seed-045	{"event": "hookwise.customer_alert", "n": 45}	pending	3	\N	\N	2026-12-01 01:38:33.875499	2026-12-01 01:38:32.875499	\N	1	1
65896fd7-3c29-44ef-b6b2-d8f42df77d3d	00000000-0000-4000-8000-000000000601	\N	seed-046	{"event": "hookwise.customer_alert", "n": 46}	sending	4	\N	\N	2026-12-01 01:37:33.875499	2026-12-01 01:37:32.875499	\N	1	0
677e68e5-f554-4e73-9212-f6955a9a171d	00000000-0000-4000-8000-000000000601	\N	seed-047	{}	delivered	5	200	\N	2026-12-01 01:36:33.875499	2026-12-01 01:36:32.875499	2026-12-01 01:36:33.875499	1	1
634fe966-3b36-4a5f-b2d0-e1a9e5a8310b	00000000-0000-4000-8000-000000000601	\N	seed-048	{}	failed	0	500	Empfänger antwortete mit HTTP 500.	2026-12-01 01:35:33.875499	2026-12-01 01:35:32.875499	2026-12-01 01:35:33.875499	1	0
d7f44bf8-dec9-48b9-a702-8fe840e14b16	00000000-0000-4000-8000-000000000601	\N	seed-049	{}	cancelled	1	\N	\N	2026-12-01 01:34:33.875499	2026-12-01 01:34:32.875499	2026-12-01 01:34:33.875499	1	1
92bf924e-6e91-4613-9803-1ad323c399b9	00000000-0000-4000-8000-000000000601	\N	seed-050	{"event": "hookwise.customer_alert", "n": 50}	pending	2	\N	\N	2026-12-01 01:33:33.875499	2026-12-01 01:33:32.875499	\N	1	0
5aa46348-c948-4b63-80f5-c6b36b421a43	00000000-0000-4000-8000-000000000601	\N	seed-051	{"event": "hookwise.customer_alert", "n": 51}	sending	3	\N	\N	2026-12-01 01:32:33.875499	2026-12-01 01:32:32.875499	\N	1	1
f53c09e8-0de6-49c3-a774-63d998292f87	00000000-0000-4000-8000-000000000601	\N	seed-052	{}	delivered	4	200	\N	2026-12-01 01:31:33.875499	2026-12-01 01:31:32.875499	2026-12-01 01:31:33.875499	1	0
060ac592-5789-43f9-98a2-7f2bfc779eee	00000000-0000-4000-8000-000000000601	\N	seed-053	{}	failed	5	500	Empfänger antwortete mit HTTP 500.	2026-12-01 01:30:33.875499	2026-12-01 01:30:32.875499	2026-12-01 01:30:33.875499	1	1
8b305a2a-e5e1-4d55-b3da-6c6168dca3b5	00000000-0000-4000-8000-000000000601	\N	seed-054	{}	cancelled	0	\N	\N	2026-12-01 01:29:33.875499	2026-12-01 01:29:32.875499	2026-12-01 01:29:33.875499	1	0
dfbef7cd-ebec-40c4-b446-b0da2ea816d8	00000000-0000-4000-8000-000000000601	\N	test:0123456789abcdef0123456789abcdef:0:0	{"event": "hookwise.customer_alert", "test": true}	pending	0	\N	\N	2026-12-01 02:23:33.875499	2026-12-01 02:23:03.875499	\N	1	0
\.


--
-- Data for Name: delivery_outbox; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.delivery_outbox (id, log_id, task_name, arguments, status, attempts, last_error, created_at, dispatched_at) FROM stdin;
\.


--
-- Data for Name: endpoint_tag; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.endpoint_tag (id, name, created_at) FROM stdin;
bb946228-ac31-44a3-a88e-09eed0675b45	prod	2026-12-01 02:23:34.063865
39731f93-39db-447a-abba-429fee18760d	db	2026-12-01 02:23:34.063872
tag-uptime-0002	uptime	2026-12-01 02:23:34.111049
tag-backups-0001	backups	2026-12-01 02:23:34.131061
\.


--
-- Data for Name: endpoint_tag_association; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.endpoint_tag_association (config_id, tag_id) FROM stdin;
cfg-ep-charlie-0000000000000000000000000000000000000000000000003	bb946228-ac31-44a3-a88e-09eed0675b45
cfg-ep-charlie-0000000000000000000000000000000000000000000000003	39731f93-39db-447a-abba-429fee18760d
cfg-charlie-000000000000000000000000000000000000000000000000003	bb946228-ac31-44a3-a88e-09eed0675b45
cfg-charlie-000000000000000000000000000000000000000000000000003	tag-uptime-0002
cfg-bravo-0000000000000000000000000000000000000000000000000002	tag-backups-0001
\.


--
-- Data for Name: event_annotation; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.event_annotation (id, user_id, log_id, text, is_pinned, created_at, updated_at) FROM stdin;
\.


--
-- Data for Name: global_mapping; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.global_mapping (id, tenant_value, company_id, description, created_at, updated_at, mapping_group_id) FROM stdin;
map-contoso-0001	contoso.com	CONTOSO	Contoso tenant	2026-12-01 02:23:34.129754	2026-12-01 02:23:34.129758	map-contoso-0001
map-contoso-0002	contoso.onmicrosoft.com	CONTOSO	Contoso tenant	2026-12-01 02:23:34.129759	2026-12-01 02:23:34.12976	map-contoso-0001
map-legacy-0001	Fabrikam.Example	FABRIKAM	\N	2026-12-01 02:23:34.129761	2026-12-01 02:23:34.129761	\N
\.


--
-- Data for Name: rbac_meta; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.rbac_meta (id, permissions_epoch) FROM stdin;
1	2
\.


--
-- Data for Name: rbac_role; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.rbac_role (id, key, name, description, is_builtin, created_at) FROM stdin;
7192b52a-cbaf-4d14-91f7-36e3188434c7	admin	Administrator	Full access including secrets, settings and user management.	t	2026-12-01 02:23:31.808816
0176d66c-21de-433a-b140-b9204ce5d31e	operator	Operator	Runs the platform day to day, including delivery credentials; no user management.	t	2026-12-01 02:23:31.815471
2fad7b74-f63d-4f4d-97c6-f7f15f7eee20	viewer	Viewer	Read-only access to dashboard, endpoints and history.	t	2026-12-01 02:23:31.819178
40000000-0000-4000-8000-000000000101	r-edit	Editable	Changed by 478	f	2026-12-01 02:23:34.231547
40000000-0000-4000-8000-000000000102	r-held	Held	\N	f	2026-12-01 02:23:34.231551
40000000-0000-4000-8000-000000000103	r-mgr	Manager	\N	f	2026-12-01 02:23:34.231552
\.


--
-- Data for Name: rbac_role_permission; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.rbac_role_permission (role_id, permission) FROM stdin;
7192b52a-cbaf-4d14-91f7-36e3188434c7	audit:read
7192b52a-cbaf-4d14-91f7-36e3188434c7	dashboard:read
7192b52a-cbaf-4d14-91f7-36e3188434c7	endpoint:archive
7192b52a-cbaf-4d14-91f7-36e3188434c7	endpoint:read
7192b52a-cbaf-4d14-91f7-36e3188434c7	endpoint:test
7192b52a-cbaf-4d14-91f7-36e3188434c7	endpoint:write
7192b52a-cbaf-4d14-91f7-36e3188434c7	history:delete
7192b52a-cbaf-4d14-91f7-36e3188434c7	history:read
7192b52a-cbaf-4d14-91f7-36e3188434c7	history:retry
7192b52a-cbaf-4d14-91f7-36e3188434c7	secret:reveal
7192b52a-cbaf-4d14-91f7-36e3188434c7	secret:rotate
7192b52a-cbaf-4d14-91f7-36e3188434c7	settings:read
7192b52a-cbaf-4d14-91f7-36e3188434c7	settings:write
7192b52a-cbaf-4d14-91f7-36e3188434c7	tenantmap:read
7192b52a-cbaf-4d14-91f7-36e3188434c7	tenantmap:write
7192b52a-cbaf-4d14-91f7-36e3188434c7	user:manage
7192b52a-cbaf-4d14-91f7-36e3188434c7	user:read
0176d66c-21de-433a-b140-b9204ce5d31e	audit:read
0176d66c-21de-433a-b140-b9204ce5d31e	dashboard:read
0176d66c-21de-433a-b140-b9204ce5d31e	endpoint:archive
0176d66c-21de-433a-b140-b9204ce5d31e	endpoint:read
0176d66c-21de-433a-b140-b9204ce5d31e	endpoint:test
0176d66c-21de-433a-b140-b9204ce5d31e	endpoint:write
0176d66c-21de-433a-b140-b9204ce5d31e	history:read
0176d66c-21de-433a-b140-b9204ce5d31e	history:retry
0176d66c-21de-433a-b140-b9204ce5d31e	secret:reveal
0176d66c-21de-433a-b140-b9204ce5d31e	secret:rotate
0176d66c-21de-433a-b140-b9204ce5d31e	settings:read
0176d66c-21de-433a-b140-b9204ce5d31e	tenantmap:read
0176d66c-21de-433a-b140-b9204ce5d31e	tenantmap:write
2fad7b74-f63d-4f4d-97c6-f7f15f7eee20	dashboard:read
2fad7b74-f63d-4f4d-97c6-f7f15f7eee20	endpoint:read
2fad7b74-f63d-4f4d-97c6-f7f15f7eee20	history:read
2fad7b74-f63d-4f4d-97c6-f7f15f7eee20	settings:read
2fad7b74-f63d-4f4d-97c6-f7f15f7eee20	tenantmap:read
40000000-0000-4000-8000-000000000101	dashboard:read
40000000-0000-4000-8000-000000000102	dashboard:read
40000000-0000-4000-8000-000000000103	user:manage
\.


--
-- Data for Name: rbac_user_role; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.rbac_user_role (user_id, role_id, granted_at, granted_by) FROM stdin;
7a098b35-2ed4-4344-8fed-31490b044fcb	7192b52a-cbaf-4d14-91f7-36e3188434c7	2026-12-01 02:23:34.238794	seed
40000000-0000-4000-8000-000000000001	40000000-0000-4000-8000-000000000102	2026-12-01 02:23:34.238798	seed
7a098b35-2ed4-4344-8fed-31490b044fcb	40000000-0000-4000-8000-000000000103	2026-12-01 02:23:34.238799	seed
4dbb2bd4-de17-4a8c-bfa9-a1c7e9b2c8e4	0176d66c-21de-433a-b140-b9204ce5d31e	2026-12-01 02:23:36.872331	backfill
f2765327-197c-4f8d-8f0b-624e2367f2bb	2fad7b74-f63d-4f4d-97c6-f7f15f7eee20	2026-12-01 02:23:37.009706	backfill
\.


--
-- Data for Name: saved_history_search; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.saved_history_search (id, user_id, name, filters, created_at, updated_at) FROM stdin;
00000000-0000-4000-8000-000000000391	4dbb2bd4-de17-4a8c-bfa9-a1c7e9b2c8e4	Failed alpha	{"status": "failed", "endpoint_id": "cfg-alpha-0000000000000000000000000000000000000000000000000001"}	2026-12-01 02:23:34.100059	2026-12-01 02:23:34.100062
\.


--
-- Data for Name: ticket_operation; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.ticket_operation (id, log_id, operation, status, ticket_id, created_at, completed_at) FROM stdin;
\.


--
-- Data for Name: user; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public."user" (id, username, password_hash, otp_secret, is_2fa_enabled, role, created_at, auth_source, entra_tid, entra_oid, upn, is_active, last_login_at, entra_role, entra_role_synced_at, is_override_active, override_role) FROM stdin;
40000000-0000-4000-8000-000000000001	u-local	scrypt:32768:8:1$KboltfoTKsBOJNzk$797c3e0875a8dfdfc230b3fa08b65ec10cdc19cbeeb0ca29ca2ca8c23bde727dec13288af1a5998e28ad562d675b0da6ced772274fa2d55f220251c4051fa5ad	gAAAAABrDi-mxLzuFwY6LyCikUeErm6zs5OQiXPgZALw7gja1wEiCplzBeDKmTHDuVHZSzIKzDBVr-QgUMPNClz6qZaugmx-ixRjKH5ZFdZWOfjnS0w8T74=	t	viewer	2026-12-01 02:23:34.232806	local	\N	\N	\N	t	\N	\N	\N	f	\N
40000000-0000-4000-8000-000000000002	u-entra	scrypt:32768:8:1$KboltfoTKsBOJNzk$797c3e0875a8dfdfc230b3fa08b65ec10cdc19cbeeb0ca29ca2ca8c23bde727dec13288af1a5998e28ad562d675b0da6ced772274fa2d55f220251c4051fa5ad	\N	f	viewer	2026-12-01 02:23:34.233546	entra	tenant-0001	oid-0002	u-entra@example.test	t	\N	viewer	\N	f	\N
40000000-0000-4000-8000-000000000003	u-disable	scrypt:32768:8:1$KboltfoTKsBOJNzk$797c3e0875a8dfdfc230b3fa08b65ec10cdc19cbeeb0ca29ca2ca8c23bde727dec13288af1a5998e28ad562d675b0da6ced772274fa2d55f220251c4051fa5ad	\N	f	viewer	2026-12-01 02:23:34.234285	local	\N	\N	\N	t	\N	\N	\N	f	\N
40000000-0000-4000-8000-000000000004	u-delete	scrypt:32768:8:1$KboltfoTKsBOJNzk$797c3e0875a8dfdfc230b3fa08b65ec10cdc19cbeeb0ca29ca2ca8c23bde727dec13288af1a5998e28ad562d675b0da6ced772274fa2d55f220251c4051fa5ad	\N	f	viewer	2026-12-01 02:23:34.234288	local	\N	\N	\N	t	\N	\N	\N	f	\N
40000000-0000-4000-8000-000000000005	u-nomfa	scrypt:32768:8:1$KboltfoTKsBOJNzk$797c3e0875a8dfdfc230b3fa08b65ec10cdc19cbeeb0ca29ca2ca8c23bde727dec13288af1a5998e28ad562d675b0da6ced772274fa2d55f220251c4051fa5ad	\N	f	viewer	2026-12-01 02:23:34.234289	local	\N	\N	\N	t	\N	\N	\N	f	\N
7a098b35-2ed4-4344-8fed-31490b044fcb	admin	scrypt:32768:8:1$OQeLvrbtiQWh1ElM$3e77242dfa1e1ea1dc7a7f57b8825e7c8326c7f80e8a0e5c8deb620926565bc4bbcc88ad388606ff4a10d8694a78fdbeb5151bdcd5b3da40e8e54b7c2b8a7c51	\N	f	admin	2026-12-01 02:23:31.93754	local	\N	\N	\N	t	2026-12-01 02:23:36.699456	\N	\N	f	\N
4dbb2bd4-de17-4a8c-bfa9-a1c7e9b2c8e4	operator	scrypt:32768:8:1$W8sI4jT8M0Npwpf0$df06ee7b2793d9f24b08d92de1ebddfb18038bbea1229738f132690bdc419ab79861380913ff42ae405890405e8d3f9a056ebe258137855c970ba7930527b4cc	\N	f	user	2026-12-01 02:23:34.050718	local	\N	\N	\N	t	2026-12-01 02:23:36.867579	\N	\N	f	\N
f2765327-197c-4f8d-8f0b-624e2367f2bb	viewer	scrypt:32768:8:1$D5TR0TPcGheC4Khh$e4ae8b2a1b0d31d004b7c71e8912a3a35e51733e235a67d603aa151056a1cdc1de4e1870d3891f8abb00985fe08a2a49d5a284bffb32cf4d5d46891a5e836953	\N	f	viewer	2026-12-01 02:23:34.050728	local	\N	\N	\N	t	2026-12-01 02:23:37.005406	\N	\N	f	\N
\.


--
-- Data for Name: user_preference; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.user_preference (id, user_id, dashboard_layout, hidden_kpis, dashboard_compact_mode, dashboard_refresh_interval, timezone, activity_buffer_size, browser_notifications_enabled, sound_notifications_enabled, created_at, updated_at) FROM stdin;
pref-admin-0001	7a098b35-2ed4-4344-8fed-31490b044fcb	["kpis","activity"]	[]	f	30	Europe/Vienna	200	f	f	2026-12-01 02:23:34.135691	2026-12-01 02:23:34.135693
\.


--
-- Data for Name: webhook_config; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.webhook_config (id, name, bearer_token, customer_id_default, board, status, ticket_type, subtype, item, priority, trigger_field, open_value, close_value, ticket_prefix, json_mapping, routing_rules, maintenance_windows, trusted_ips, last_rotated_at, created_at, last_seen_at, is_enabled, is_pinned, description_template, hmac_secret, is_draft, display_order, ai_prompt_template, ai_rca_enabled, bearer_auth_enabled, global_routing_enabled, config_health_status, config_health_message, last_ip, close_status, summary_remove_strings, timeout_alerts_enabled, timeout_hours, timeout_ticket_id, last_stale_alert_at, bearer_token_last4, rate_limit_per_minute, retry_enabled, retry_max_attempts, retry_base_delay_seconds, retry_max_delay_seconds, allow_unauthenticated, archived_at, notify_failure_threshold, notify_window_minutes, last_threshold_alert_at, auto_link_configuration_enabled, stale_checked_at, stale_check_result, stale_check_error, connectwise_delivery_enabled, forwarding_enabled) FROM stdin;
cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	gAAAAABrDi-mbX3bdUnQSjybATQP3IBD4wtSndNij_7AzurEkCG3thBRhYrqlrW7Oo0Bd67U3rapAKbKTfj2M5klP3zeCiJLwePLS6ktkINh8SzW0hGcyLY=	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	2026-12-01 02:23:34.058506	\N	t	f	\N	\N	f	1	\N	f	t	f	OK	\N	\N	\N	\N	f	24	\N	\N	\N	60	t	5	1	300	f	\N	\N	60	\N	f	\N	\N	\N	t	t
cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	gAAAAABrDi-m3vHjMB7Bhvbtd9zLFL27_GCC2mD8UdpJ7eCpgVIxX4hNe7yXI2qBsMX-h5o2fTANGWIDFNXE3Xde9mA6zMDO5gzBaeH4m_08SbWlfyOVMdA=	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	2026-12-01 02:23:34.061198	\N	f	f	\N	\N	f	2	\N	f	t	f	OK	\N	\N	\N	\N	f	24	\N	\N	\N	60	t	5	1	300	f	\N	\N	60	\N	f	\N	\N	\N	t	t
cfg-ep-charlie-0000000000000000000000000000000000000000000000003	Charlie edit	gAAAAABrDi-mrN_vffASYpH_mICqIWIuI1y5Zd9G3YleNe2TeyRwGH1YNyAE9GFPeuVxaPytbm5V9C_9DSpjZSAGTLZNfrqDTsS6fc0uA5b-jn7MgIM20yk=	ACME	Service Board	New	\N	\N	\N	Priority 2	heartbeat.status	0	1	\N	{"summary": "$.title"}	\N	[]	\N	\N	2026-12-01 02:23:34.064913	\N	t	f	\N	gAAAAABrDi-mRFrVBXzV-8JCpnH_NwwqCaWGXam0bBd4ZeHEKayLtPVFs9g_SfZsPEIj7vqQAmJder9ajvZADyK-VK7gquX0I3ha3XUhKfont1HTxA3ozdI=	f	3	Explain <it> & fix	f	t	f	OK	\N	\N	\N	\N	f	24	\N	\N	0003	60	t	5	1	300	f	\N	\N	60	\N	f	\N	\N	\N	t	t
cfg-ep-delta-000000000000000000000000000000000000000000000000004	Delta archived	gAAAAABrDi-mzkWXbB1ABNLOXNvHSwXiUgvhioCfzfhE5nD7dPXI5YZLLul9oGijnS2wmfbVD1ACAajU43lH1Yttm4W_W5r0G3Ra5s3W-AbU4Eb2j8R-qFg=	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	2026-12-01 02:23:34.065629	\N	f	f	\N	\N	f	4	\N	f	t	f	OK	\N	\N	\N	\N	f	24	\N	\N	\N	60	t	5	1	300	f	2026-11-30 02:23:33.875499+00	\N	60	\N	f	\N	\N	\N	t	t
cfg-ep-echo-0000000000000000000000000000000000000000000000000005	Echo rotate	gAAAAABrDi-md_d6GV2gNlc6YdercXxl0c4-NkcExZWy4vY8dRSQd8hFD862T2ghf-T2bupYeHe-rYbbId7pHkBPw4rOvIkb31WNpcnLOh6YRbRxPt7Np8g=	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	2026-12-01 02:23:34.066277	\N	t	f	\N	\N	f	5	\N	f	t	f	OK	\N	\N	\N	\N	f	24	\N	\N	\N	60	t	5	1	300	f	\N	\N	60	\N	f	\N	\N	\N	t	t
cfg-hist-charlie-00000000000000000000000000000000000000000000003	Charlie paused	gAAAAABrDi-m6QCNFMlHXYY85r9X5wQEqpS5zKKLw_kc5ctCAQbgleiTgxrbT2tHRydVzgDUsFpDmZPhrHkaEwkrQ3mepZo7K8cxJh1lT-ixxEb9oTEierI=	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	2026-12-01 02:23:34.083841	\N	f	f	\N	\N	t	3	\N	f	t	f	OK	\N	\N	\N	\N	f	24	\N	\N	\N	60	t	5	1	300	f	\N	\N	60	\N	f	\N	\N	\N	t	t
cfg-charlie-000000000000000000000000000000000000000000000000003	Charlie heartbeat	gAAAAABrDi-m9eyh7GAX3cLwDTOh7n-CYplmQO7h3MhEJiXV3-E_Kf0NmiMZfxppng2yMGvDOR2ybB7wczXoOyGR9n5KRyhhanrb1uyG3rS1T2J6Oe1JpuA=	Globex	Ops Board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	2026-11-21 03:23:33.875499	2026-12-01 02:23:34.112638	2026-11-30 21:23:33.875499	t	t	\N	\N	f	0	\N	f	t	f	WARNING	Token expires soon	198.51.100.4	\N	\N	t	2	\N	2026-12-01 01:23:33.875499	0003	60	t	5	1	300	f	\N	\N	60	\N	f	2026-12-01 01:53:33.875499+00	create_failed	ConnectWise unreachable	t	t
cfg-delta-draft-0000000000000000000000000000000000000000000004	Delta draft	gAAAAABrDi-m7kMufLsqKWx39k0y8wG9UzgBTjAebPz2yULHSfwlvZQrjUHQ7Po3tF46g2eASEGCNUB4aEEtSHOxnacKZOQ_Ja_wYFzuRTGYA-L3ACLHtOo=	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	2026-12-01 02:23:34.114333	\N	t	f	\N	\N	t	3	\N	f	t	f	OK	\N	\N	\N	\N	f	24	\N	\N	\N	60	t	5	1	300	f	\N	\N	60	\N	f	\N	\N	\N	t	t
cfg-echo-archived-00000000000000000000000000000000000000000005	Echo archived	gAAAAABrDi-mVqKNpLEeqNb1uzZdgUz7eyyiZyqbPZ5oOoaAQCa524PvMRgEjRnP2g2ReZINeoLTHwFu0vRTdb8YKuVhrwGVETXsn5R0X11vQVqWiKHI8xs=	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	2026-12-01 02:23:34.115124	\N	t	f	\N	\N	f	4	\N	f	t	f	OK	\N	\N	\N	\N	f	24	\N	\N	\N	60	t	5	1	300	f	2026-11-29 02:23:33.875499+00	\N	60	\N	f	\N	\N	\N	t	t
\.


--
-- Data for Name: webhook_log; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.webhook_log (id, config_id, request_id, payload, status, error_message, ticket_id, created_at, action, headers, matched_rule, processing_time, source_ip, retry_count, correlation_id, received_at, queued_at, processing_started_at, connectwise_started_at, connectwise_responded_at, completed_at, connectwise_duration_ms, error_type, error_chain, replay_of_log_id, retry_exhausted_at, configuration_link_status, configuration_id) FROM stdin;
368ca37e-f8da-4db8-8d23-5a3396e71383	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\\u00dcn\\u00efc\\u00f8d\\u00e9 \\u2713"}	processed	\N	1000	2026-12-01 02:23:34.075156	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	2026-12-01 01:23:33.875499	2026-12-01 02:23:34.075153	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
39e8c821-c56d-49b5-a7ea-1776534ebdfc	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\\u00dcn\\u00efc\\u00f8d\\u00e9 \\u2713"}	failed	\N	\N	2026-12-01 02:23:34.075163	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	2026-12-01 00:23:33.875499	2026-12-01 02:23:34.075162	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
bf7fb7dc-c434-4bf0-9db1-2d7508499820	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\\u00dcn\\u00efc\\u00f8d\\u00e9 \\u2713"}	dlq	\N	\N	2026-12-01 02:23:34.075167	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	2026-11-30 23:23:33.875499	2026-12-01 02:23:34.075167	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
00000000-0000-4000-8000-000000000301	cfg-alpha-0000000000000000000000000000000000000000000000000001	hist-req-301	{"api_key": "s3cr3t", "score": 1e2, "nested": {"Password": "x", "ok": [1, 2.50]}, "name": "Zoë"}	retrying	HTTP 502 from ConnectWise	\N	2026-12-01 02:13:33.875499	\N	{"Authorization": "Bearer abc", "X-Trace": "t1"}	rule-a	1.25	198.51.100.4	2	corr-0301	2026-12-01 01:23:33.875499	2026-12-01 01:24:33.875499	2026-12-01 01:25:33.875499	2026-12-01 01:25:33.875499	2026-12-01 01:26:33.875499	\N	\N	cw_timeout	[{"stage": "connectwise", "token": "zzz", "detail": {"status": 502}}]	\N	2026-12-01 01:53:33.875499	\N	\N
00000000-0000-4000-8000-000000000302	cfg-alpha-0000000000000000000000000000000000000000000000000001	hist-req-302	not json{	failed	Bad payload	\N	2026-12-01 02:12:33.875499	\N	\N	\N	\N	\N	0	\N	2026-12-01 01:23:33.875499	2026-12-01 02:23:34.087339	\N	\N	\N	\N	\N	parse_error	broken	\N	\N	\N	\N
00000000-0000-4000-8000-000000000303	cfg-alpha-0000000000000000000000000000000000000000000000000001	hist-req-303	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	dlq	\N	\N	2026-12-01 02:11:33.875499	\N	\N	\N	\N	\N	5	\N	2026-12-01 01:23:33.875499	2026-12-01 02:23:34.088594	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
00000000-0000-4000-8000-000000000304	cfg-alpha-0000000000000000000000000000000000000000000000000001	hist-req-304	{"monitor": {"name": "web-9"}}	processed	\N	2001	2026-12-01 02:10:33.875499	close	\N	\N	0.5	\N	0	\N	2026-12-01 01:23:33.875499	2026-12-01 02:23:34.089774	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
00000000-0000-4000-8000-000000000305	cfg-hist-charlie-00000000000000000000000000000000000000000000003	hist-req-305	{"monitor": {"name": "c-1"}}	failed	\N	\N	2026-12-01 02:09:33.875499	\N	\N	\N	\N	\N	0	\N	2026-12-01 01:23:33.875499	2026-12-01 02:23:34.089777	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
00000000-0000-4000-8000-000000000306	cfg-hist-charlie-00000000000000000000000000000000000000000000003	hist-req-306	{"monitor": {"name": "c-2"}}	dlq	\N	\N	2026-12-01 02:08:33.875499	\N	\N	\N	\N	\N	0	\N	2026-12-01 01:23:33.875499	2026-12-01 02:23:34.089778	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
00000000-0000-4000-8000-000000000307	cfg-alpha-0000000000000000000000000000000000000000000000000001	hist-req-307	{"monitor": {"name": "bulk-victim"}}	skipped	\N	\N	2026-12-01 02:07:33.875499	\N	\N	\N	\N	\N	0	\N	2026-12-01 01:23:33.875499	2026-12-01 02:23:34.089778	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
00000000-0000-4000-8000-000000000308	cfg-alpha-0000000000000000000000000000000000000000000000000001	hist-req-308	{"monitor": {"name": "single-victim"}}	processed	\N	\N	2026-12-01 02:06:33.875499	create	\N	\N	\N	\N	0	\N	2026-12-01 01:23:33.875499	2026-12-01 02:23:34.089779	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
00000000-0000-4000-8000-000000000200	cfg-charlie-000000000000000000000000000000000000000000000000003	req-c000	{"heartbeat": {"status": 1}}	processed	\N	2001	2026-11-29 01:23:33.875499	close	\N	\N	0.25	198.51.100.4	0	\N	2026-11-29 01:23:33.875499	2026-12-01 02:23:34.117193	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
00000000-0000-4000-8000-000000000201	cfg-charlie-000000000000000000000000000000000000000000000000003	req-c001	{"heartbeat": {"status": 0}}	skipped	duplicate alert	\N	2026-12-01 01:33:33.875499	\N	\N	\N	0.1	198.51.100.4	0	\N	2026-12-01 01:33:33.875499	2026-12-01 02:23:34.117196	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
00000000-0000-4000-8000-000000000101	cfg-charlie-000000000000000000000000000000000000000000000000003	req-c002	{"token": "abc", "nested": {"password": "x", "ok": 1, "list": [{"api_key": "k"}]}, "monitor": "db-1"}	processed	\N	2002	2026-12-01 01:43:33.875499	update	\N	\N	1.5	198.51.100.4	0	\N	2026-12-01 01:43:33.875499	2026-12-01 02:23:34.117197	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
\.


--
-- Data for Name: webhook_retry_attempt; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.webhook_retry_attempt (id, log_id, attempt_number, scheduled_at, started_at, completed_at, retry_interval_seconds, status, error_message) FROM stdin;
00000000-0000-4000-8000-000000000311	00000000-0000-4000-8000-000000000301	1	2026-12-01 01:34:33.875499	2026-12-01 01:35:33.875499	\N	2.5	failed	attempt 1 failed
00000000-0000-4000-8000-000000000312	00000000-0000-4000-8000-000000000301	2	2026-12-01 01:35:33.875499	2026-12-01 01:36:33.875499	\N	5	failed	attempt 2 failed
\.


--
-- Name: rbac_meta_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.rbac_meta_id_seq', 1, false);


--
-- Name: alembic_version alembic_version_pkc; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.alembic_version
    ADD CONSTRAINT alembic_version_pkc PRIMARY KEY (version_num);


--
-- Name: audit_log audit_log_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.audit_log
    ADD CONSTRAINT audit_log_pkey PRIMARY KEY (id);


--
-- Name: cipp_defender_incident_state cipp_defender_incident_state_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cipp_defender_incident_state
    ADD CONSTRAINT cipp_defender_incident_state_pkey PRIMARY KEY (id);


--
-- Name: customer_webhook_delivery customer_webhook_delivery_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_webhook_delivery
    ADD CONSTRAINT customer_webhook_delivery_pkey PRIMARY KEY (id);


--
-- Name: customer_webhook customer_webhook_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_webhook
    ADD CONSTRAINT customer_webhook_pkey PRIMARY KEY (id);


--
-- Name: delivery_outbox delivery_outbox_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.delivery_outbox
    ADD CONSTRAINT delivery_outbox_pkey PRIMARY KEY (id);


--
-- Name: endpoint_tag_association endpoint_tag_association_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.endpoint_tag_association
    ADD CONSTRAINT endpoint_tag_association_pkey PRIMARY KEY (config_id, tag_id);


--
-- Name: endpoint_tag endpoint_tag_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.endpoint_tag
    ADD CONSTRAINT endpoint_tag_pkey PRIMARY KEY (id);


--
-- Name: event_annotation event_annotation_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.event_annotation
    ADD CONSTRAINT event_annotation_pkey PRIMARY KEY (id);


--
-- Name: global_mapping global_mapping_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.global_mapping
    ADD CONSTRAINT global_mapping_pkey PRIMARY KEY (id);


--
-- Name: rbac_meta rbac_meta_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.rbac_meta
    ADD CONSTRAINT rbac_meta_pkey PRIMARY KEY (id);


--
-- Name: rbac_role rbac_role_key_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.rbac_role
    ADD CONSTRAINT rbac_role_key_key UNIQUE (key);


--
-- Name: rbac_role_permission rbac_role_permission_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.rbac_role_permission
    ADD CONSTRAINT rbac_role_permission_pkey PRIMARY KEY (role_id, permission);


--
-- Name: rbac_role rbac_role_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.rbac_role
    ADD CONSTRAINT rbac_role_pkey PRIMARY KEY (id);


--
-- Name: rbac_user_role rbac_user_role_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.rbac_user_role
    ADD CONSTRAINT rbac_user_role_pkey PRIMARY KEY (user_id, role_id);


--
-- Name: saved_history_search saved_history_search_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.saved_history_search
    ADD CONSTRAINT saved_history_search_pkey PRIMARY KEY (id);


--
-- Name: ticket_operation ticket_operation_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ticket_operation
    ADD CONSTRAINT ticket_operation_pkey PRIMARY KEY (id);


--
-- Name: cipp_defender_incident_state uq_cipp_defender_incident_config_tenant_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cipp_defender_incident_state
    ADD CONSTRAINT uq_cipp_defender_incident_config_tenant_key UNIQUE (config_id, tenant_key, incident_key);


--
-- Name: customer_webhook_delivery uq_customer_webhook_event; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_webhook_delivery
    ADD CONSTRAINT uq_customer_webhook_event UNIQUE (webhook_id, event_key);


--
-- Name: webhook_retry_attempt uq_retry_attempt_log_number; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.webhook_retry_attempt
    ADD CONSTRAINT uq_retry_attempt_log_number UNIQUE (log_id, attempt_number);


--
-- Name: ticket_operation uq_ticket_operation_log_operation; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ticket_operation
    ADD CONSTRAINT uq_ticket_operation_log_operation UNIQUE (log_id, operation);


--
-- Name: webhook_log uq_webhook_log_config_request; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.webhook_log
    ADD CONSTRAINT uq_webhook_log_config_request UNIQUE (config_id, request_id);


--
-- Name: user user_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public."user"
    ADD CONSTRAINT user_pkey PRIMARY KEY (id);


--
-- Name: user_preference user_preference_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.user_preference
    ADD CONSTRAINT user_preference_pkey PRIMARY KEY (id);


--
-- Name: user user_username_key; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public."user"
    ADD CONSTRAINT user_username_key UNIQUE (username);


--
-- Name: webhook_config webhook_config_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.webhook_config
    ADD CONSTRAINT webhook_config_pkey PRIMARY KEY (id);


--
-- Name: webhook_log webhook_log_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.webhook_log
    ADD CONSTRAINT webhook_log_pkey PRIMARY KEY (id);


--
-- Name: webhook_retry_attempt webhook_retry_attempt_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.webhook_retry_attempt
    ADD CONSTRAINT webhook_retry_attempt_pkey PRIMARY KEY (id);


--
-- Name: ix_audit_log_created_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_audit_log_created_at ON public.audit_log USING btree (created_at);


--
-- Name: ix_cipp_defender_incident_config_tenant_bundle; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_cipp_defender_incident_config_tenant_bundle ON public.cipp_defender_incident_state USING btree (config_id, tenant_key, bundle_key);


--
-- Name: ix_cipp_defender_incident_state_config_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_cipp_defender_incident_state_config_id ON public.cipp_defender_incident_state USING btree (config_id);


--
-- Name: ix_cipp_defender_incident_state_ticket_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_cipp_defender_incident_state_ticket_id ON public.cipp_defender_incident_state USING btree (ticket_id);


--
-- Name: ix_customer_delivery_due; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_customer_delivery_due ON public.customer_webhook_delivery USING btree (status, next_attempt_at);


--
-- Name: ix_customer_webhook_company_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_customer_webhook_company_id ON public.customer_webhook USING btree (company_id);


--
-- Name: ix_delivery_outbox_created_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_delivery_outbox_created_at ON public.delivery_outbox USING btree (created_at);


--
-- Name: ix_delivery_outbox_log_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX ix_delivery_outbox_log_id ON public.delivery_outbox USING btree (log_id);


--
-- Name: ix_delivery_outbox_status; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_delivery_outbox_status ON public.delivery_outbox USING btree (status);


--
-- Name: ix_endpoint_tag_name; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX ix_endpoint_tag_name ON public.endpoint_tag USING btree (name);


--
-- Name: ix_event_annotation_log_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_event_annotation_log_id ON public.event_annotation USING btree (log_id);


--
-- Name: ix_event_annotation_user_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_event_annotation_user_id ON public.event_annotation USING btree (user_id);


--
-- Name: ix_global_mapping_mapping_group_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_global_mapping_mapping_group_id ON public.global_mapping USING btree (mapping_group_id);


--
-- Name: ix_global_mapping_tenant_value; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX ix_global_mapping_tenant_value ON public.global_mapping USING btree (tenant_value);


--
-- Name: ix_saved_history_search_user_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_saved_history_search_user_id ON public.saved_history_search USING btree (user_id);


--
-- Name: ix_ticket_operation_log_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_ticket_operation_log_id ON public.ticket_operation USING btree (log_id);


--
-- Name: ix_user_entra_oid; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_user_entra_oid ON public."user" USING btree (entra_oid);


--
-- Name: ix_user_entra_role; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_user_entra_role ON public."user" USING btree (entra_role);


--
-- Name: ix_user_override_role; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_user_override_role ON public."user" USING btree (override_role);


--
-- Name: ix_user_preference_user_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX ix_user_preference_user_id ON public.user_preference USING btree (user_id);


--
-- Name: ix_user_upn; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_user_upn ON public."user" USING btree (upn);


--
-- Name: ix_webhook_config_bearer_token_last4; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_config_bearer_token_last4 ON public.webhook_config USING btree (bearer_token_last4);


--
-- Name: ix_webhook_log_config_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_config_id ON public.webhook_log USING btree (config_id);


--
-- Name: ix_webhook_log_config_request; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_config_request ON public.webhook_log USING btree (config_id, request_id);


--
-- Name: ix_webhook_log_config_status_created; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_config_status_created ON public.webhook_log USING btree (config_id, status, created_at);


--
-- Name: ix_webhook_log_correlation_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_correlation_id ON public.webhook_log USING btree (correlation_id);


--
-- Name: ix_webhook_log_created_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_created_at ON public.webhook_log USING btree (created_at);


--
-- Name: ix_webhook_log_error_type; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_error_type ON public.webhook_log USING btree (error_type);


--
-- Name: ix_webhook_log_processing_time; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_processing_time ON public.webhook_log USING btree (processing_time);


--
-- Name: ix_webhook_log_received_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_received_at ON public.webhook_log USING btree (received_at);


--
-- Name: ix_webhook_log_replay_of_log_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_replay_of_log_id ON public.webhook_log USING btree (replay_of_log_id);


--
-- Name: ix_webhook_log_request_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_request_id ON public.webhook_log USING btree (request_id);


--
-- Name: ix_webhook_log_source_ip; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_source_ip ON public.webhook_log USING btree (source_ip);


--
-- Name: ix_webhook_log_status; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_status ON public.webhook_log USING btree (status);


--
-- Name: ix_webhook_log_status_created; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_status_created ON public.webhook_log USING btree (status, created_at);


--
-- Name: ix_webhook_log_ticket_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_log_ticket_id ON public.webhook_log USING btree (ticket_id);


--
-- Name: ix_webhook_retry_attempt_log_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_retry_attempt_log_id ON public.webhook_retry_attempt USING btree (log_id);


--
-- Name: ix_webhook_retry_attempt_status; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX ix_webhook_retry_attempt_status ON public.webhook_retry_attempt USING btree (status);


--
-- Name: cipp_defender_incident_state cipp_defender_incident_state_config_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.cipp_defender_incident_state
    ADD CONSTRAINT cipp_defender_incident_state_config_id_fkey FOREIGN KEY (config_id) REFERENCES public.webhook_config(id) ON DELETE CASCADE;


--
-- Name: customer_webhook customer_webhook_config_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_webhook
    ADD CONSTRAINT customer_webhook_config_id_fkey FOREIGN KEY (config_id) REFERENCES public.webhook_config(id) ON DELETE CASCADE;


--
-- Name: customer_webhook_delivery customer_webhook_delivery_log_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_webhook_delivery
    ADD CONSTRAINT customer_webhook_delivery_log_id_fkey FOREIGN KEY (log_id) REFERENCES public.webhook_log(id) ON DELETE SET NULL;


--
-- Name: customer_webhook_delivery customer_webhook_delivery_webhook_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.customer_webhook_delivery
    ADD CONSTRAINT customer_webhook_delivery_webhook_id_fkey FOREIGN KEY (webhook_id) REFERENCES public.customer_webhook(id) ON DELETE CASCADE;


--
-- Name: delivery_outbox delivery_outbox_log_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.delivery_outbox
    ADD CONSTRAINT delivery_outbox_log_id_fkey FOREIGN KEY (log_id) REFERENCES public.webhook_log(id) ON DELETE CASCADE;


--
-- Name: endpoint_tag_association endpoint_tag_association_config_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.endpoint_tag_association
    ADD CONSTRAINT endpoint_tag_association_config_id_fkey FOREIGN KEY (config_id) REFERENCES public.webhook_config(id) ON DELETE CASCADE;


--
-- Name: endpoint_tag_association endpoint_tag_association_tag_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.endpoint_tag_association
    ADD CONSTRAINT endpoint_tag_association_tag_id_fkey FOREIGN KEY (tag_id) REFERENCES public.endpoint_tag(id) ON DELETE CASCADE;


--
-- Name: event_annotation event_annotation_log_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.event_annotation
    ADD CONSTRAINT event_annotation_log_id_fkey FOREIGN KEY (log_id) REFERENCES public.webhook_log(id) ON DELETE CASCADE;


--
-- Name: event_annotation event_annotation_user_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.event_annotation
    ADD CONSTRAINT event_annotation_user_id_fkey FOREIGN KEY (user_id) REFERENCES public."user"(id) ON DELETE CASCADE;


--
-- Name: webhook_log fk_webhook_log_config_id_webhook_config; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.webhook_log
    ADD CONSTRAINT fk_webhook_log_config_id_webhook_config FOREIGN KEY (config_id) REFERENCES public.webhook_config(id) ON DELETE CASCADE;


--
-- Name: webhook_log fk_webhook_log_replay_of_log_id; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.webhook_log
    ADD CONSTRAINT fk_webhook_log_replay_of_log_id FOREIGN KEY (replay_of_log_id) REFERENCES public.webhook_log(id) ON DELETE SET NULL;


--
-- Name: saved_history_search saved_history_search_user_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.saved_history_search
    ADD CONSTRAINT saved_history_search_user_id_fkey FOREIGN KEY (user_id) REFERENCES public."user"(id) ON DELETE CASCADE;


--
-- Name: ticket_operation ticket_operation_log_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ticket_operation
    ADD CONSTRAINT ticket_operation_log_id_fkey FOREIGN KEY (log_id) REFERENCES public.webhook_log(id) ON DELETE CASCADE;


--
-- Name: user_preference user_preference_user_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.user_preference
    ADD CONSTRAINT user_preference_user_id_fkey FOREIGN KEY (user_id) REFERENCES public."user"(id) ON DELETE CASCADE;


--
-- Name: webhook_retry_attempt webhook_retry_attempt_log_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.webhook_retry_attempt
    ADD CONSTRAINT webhook_retry_attempt_log_id_fkey FOREIGN KEY (log_id) REFERENCES public.webhook_log(id) ON DELETE CASCADE;


--
-- PostgreSQL database dump complete
--

\unrestrict CC8wbzDWFb0gb1Wff22EgZerkSXyTBo0gVFl9GkhAXuazdJilvuFRh9imkOidYC

