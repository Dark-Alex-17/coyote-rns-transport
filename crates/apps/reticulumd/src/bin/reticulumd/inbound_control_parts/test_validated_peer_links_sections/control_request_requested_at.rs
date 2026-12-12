    #[test]
    fn control_request_with_an_integer_requested_at_is_answered() {
        let daemon = ready_propagation_daemon();
        let remote_private =
            rns_transport::identity::PrivateIdentity::new_from_rand(rand_core::OsRng);
        let remote_identity = *remote_private.as_identity();
        let payload = control_request_at(
            rmpv::Value::from(1_700_000_000_u64),
            "/get",
            rmpv::Value::Array(vec![rmpv::Value::Nil, rmpv::Value::Nil]),
        );

        let response = handle_control_request(
            &daemon,
            &test_control_context(),
            &test_link_id(),
            payload.as_slice(),
            Some(&remote_identity),
            true,
        );

        let ControlResponse::Rmpv(rmpv::Value::Array(entries)) = response else {
            panic!("expected propagation /get response array");
        };
        assert!(entries.is_empty());
    }

    #[test]
    fn control_request_with_a_nil_requested_at_is_invalid_data() {
        let daemon = ready_propagation_daemon();
        let remote_private =
            rns_transport::identity::PrivateIdentity::new_from_rand(rand_core::OsRng);
        let remote_identity = *remote_private.as_identity();
        let payload = control_request_at(
            rmpv::Value::Nil,
            "/get",
            rmpv::Value::Array(vec![rmpv::Value::Nil, rmpv::Value::Nil]),
        );

        let response = handle_control_request(
            &daemon,
            &test_control_context(),
            &test_link_id(),
            payload.as_slice(),
            Some(&remote_identity),
            true,
        );

        assert!(matches!(response, ControlResponse::Code(0xF4)));
    }
