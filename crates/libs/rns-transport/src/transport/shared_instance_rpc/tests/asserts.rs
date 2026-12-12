use super::super::RpcError;

pub(super) fn assert_decode<T: std::fmt::Debug>(result: &Result<T, RpcError>, names: &str) {
    match result {
        Err(RpcError::Decode(text)) => assert!(text.contains(names), "{text:?} lacks {names:?}"),
        other => panic!("expected Decode naming {names:?}, got {other:?}"),
    }
}
