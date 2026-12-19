#![ allow( dead_code ) ]

wasm_bindgen_test_configure!( run_in_browser );



// What's tested:
//
// Tests send to an echo server which just bounces back all data.
//
// ✔ WsMeta::connect: Verify error when connecting to a wrong port
// ✔ WsMeta::connect: Verify error when connecting to a forbidden port
// ✔ WsMeta::connect: Verify error when connecting to wss:// on ws:// server
// ✔ WsMeta::connect: Verify we can connect with the http scheme
// ✔ Verify the state method
// ✔ Verify closing from WsStream
// ✔ Verify url method
// ✔ Verify sending no subprotocols
//   note: we currently don't have a backend server that supports protocols,
//   so there is no test for testing usage of protocols
// ✔ Verify closing with a valid code
// ✔ Verify error upon closing with invalid code
// ✔ Verify closing with a valid code and reason
// ✔ Verfiy close_reason with an invalid close code
// ✔ Verfiy close_reason with an invalid reason string
// ✔ Verfiy Debug impl
//
use
{
	futures::sink         :: SinkExt ,
	log                   :: *       ,
	wasm_bindgen::prelude :: *       ,
	wasm_bindgen_test     :: *       ,
	ws_stream_wasm        :: *       ,
};


const URL: &str = "ws://127.0.0.1:3212/";


// WsMeta::connect: Verify error when connecting to a wrong port
//
#[ wasm_bindgen_test ]
//
async fn connect_wrong_port()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: connect_wrong_port" );
	let err = WsMeta::connect( "ws://127.0.0.1:33212/", None ).await;

	assert!( err.is_err() );

	let err = err.unwrap_err();

	assert_eq!
	(
		WsErr::ConnectionFailed
		{
			event: CloseEvent
			{
				was_clean: false          ,
				code     : 1006           ,
				reason   : "".to_string() ,
			}
		},
		err,
	);
}



// WsMeta::connect: Verify error when connecting to a forbidden port
//
#[ wasm_bindgen_test ]
//
async fn connect_forbidden_port()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: connect_forbidden_port" );
	let err = WsMeta::connect( "ws://127.0.0.1:6000/", None ).await;

	assert!( err.is_err() );

	let err = err.unwrap_err();

	assert!( matches!(err, WsErr::ConnectionFailed { .. }) );
}



// WsMeta::connect: Verify error when connecting to wss:// on ws:// server
//
#[ wasm_bindgen_test ]
//
async fn connect_wrong_wss()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: connect_wrong_wss" );
	let err = WsMeta::connect( "wss://127.0.0.1:3212/", None ).await;

	assert!( err.is_err() );

	let err = err.unwrap_err();

	assert_eq!
	(
		WsErr::ConnectionFailed
		{
			event: CloseEvent
			{
				was_clean: false          ,
				code     : 1006           ,
				reason   : "".to_string() ,
			}
		},
		err,
	);
}



// WsMeta::connect: Verify we can connect to a TLS server.
// Note getting the mkcert certificate authority accepted by firefox in github CI is
// a royal pain, so disabling this test in CI.
//
#[ cfg( feature = "not_ci" ) ]
#[ wasm_bindgen_test ]
//
async fn connect_to_tls()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: connect_to_tls" );
	let err = WsMeta::connect( "wss://127.0.0.1:8443/", None ).await;

	assert!( err.is_ok(), "{err:?}" );
}



// WsMeta::connect: Verify error when connecting to wss:// on ws:// server
//
#[ wasm_bindgen_test ]
//
async fn connect_to_tls_wrong_protocol()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: connect_to_tls_wrong_protocol" );
	let err = WsMeta::connect( "ws://127.0.0.1:8443/", None ).await;

	assert!( err.is_err() );

	let err = err.unwrap_err();

	assert_eq!
	(
		WsErr::ConnectionFailed
		{
			event: CloseEvent
			{
				was_clean: false          ,
				code     : 1006           ,
				reason   : "".to_string() ,
			}
		},
		err,
	);
}



// WsMeta::connect: Verify we can connect using http protocol.
// This used to be an error.
//
#[ wasm_bindgen_test ]
//
async fn connect_with_http_protocol()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: connect_with_http_protocol" );
	let conn = WsMeta::connect( "http://127.0.0.1:3212/", None ).await;

	assert!( conn.is_ok() );
}



// Verify state method.
//
#[ wasm_bindgen_test ]
//
async fn state()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: state" );
	let (ws, wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );

	assert_eq!( WsState::Open, ws  .ready_state() );
	assert_eq!( WsState::Open, wsio.ready_state() );

	ws.wrapped().close().expect_throw( "close WebSocket" );

	assert_eq!( WsState::Closing, ws  .ready_state() );
	assert_eq!( WsState::Closing, wsio.ready_state() );

	ws.close().await.expect_throw( "close ws" );

	assert_eq!( WsState::Closed, ws  .ready_state() );
	assert_eq!( WsState::Closed, wsio.ready_state() );
}



// Verify closing from WsStream.
//
#[ wasm_bindgen_test ]
//
async fn close_from_wsio()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: close_from_wsio" );
	let (ws, mut wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );

	assert_eq!( WsState::Open, ws.ready_state() );

	SinkExt::close( &mut wsio ).await.expect( "close wsio sink" );

	assert_eq!( WsState::Closed, wsio.ready_state() );
	assert_eq!( WsState::Closed, ws  .ready_state() );
}


// Verify url method.
//
#[ wasm_bindgen_test ]
//
async fn url()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: url" );
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );

	assert_eq!( URL, ws.url() );
}


// Verify protocols.
//
#[ wasm_bindgen_test ]
//
async fn no_protocols()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: no_protocols" );
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );

	assert_eq!( "", ws.protocol() );
} /*
// Verify protocols.
// This doesn't work with tungstenite for the moment.
//
#[ wasm_bindgen_test ]
//
async fn protocols_server_accept_none()
{
let _ = console_log::init_with_level( Level::Trace );

info!( "starting test: protocols_server_accept_none" );

let (ws, _wsio) = WsMeta::connect( URL, vec![ "chat" ] ).await.expect_throw( "Could not create websocket" );

assert_eq!( "", ws.protocol() );
}
 */


// Verify that closing a closed connection returns an error, for all close methods.
//
#[ wasm_bindgen_test ]
//
async fn close_twice()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: close_twice" );
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );
	let res         = ws.close().await;

	assert!( res.is_ok() );

	assert_eq!( ws.close().await.unwrap_err()         , WsErr::ConnectionNotOpen );
	assert_eq!( ws.close_code(1000).await.unwrap_err(), WsErr::ConnectionNotOpen );
	assert_eq!( ws.close_reason(1000, "Normal shutdown").await.unwrap_err(), WsErr::ConnectionNotOpen );
}


#[ wasm_bindgen_test ]
//
async fn close_code_valid()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: close_code_valid" );
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );
	let res         = ws.close_code( 1000 ).await;

	assert!( res.is_ok() );
}


// Verify close_code with an invalid code.
//
#[ wasm_bindgen_test ]
//
async fn close_code_invalid()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: close_code_invalid" );
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );
	let res         = ws.close_code(500).await;

	assert_eq!( WsErr::InvalidCloseCode { supplied: 500 }, res.unwrap_err() );
}


// Verify close_reason.
//
#[ wasm_bindgen_test ]
//
async fn close_reason_valid()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: close_reason_valid" );
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );
	let res         = ws.close_reason( 1000, "Normal shutdown" ).await;

	assert!( res.is_ok() );
}


// Verify close_reason with an invalid code.
//
#[ wasm_bindgen_test ]
//
async fn close_reason_invalid_code()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: close_reason_invalid_code" );
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );
	let res         = ws.close_reason( 500, "Normal Shutdown" ).await;

	assert_eq!( WsErr::InvalidCloseCode { supplied: 500 }, res.unwrap_err() );
}


// Verify close_reason with a reason string that is too long.
//
#[ wasm_bindgen_test ]
//
async fn close_reason_invalid()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: close_reason_invalid" );
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );
	let res         = ws.close_reason( 1000, vec!["a"; 124].join("") ).await;

	assert_eq!( WsErr::ReasonStringToLong, res.unwrap_err() );
}


// Verify Debug impl.
//
#[ wasm_bindgen_test ]
//
async fn debug()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: debug" );
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );

	assert_eq!( format!("WsMeta for connection: {URL}"), format!("{ws:?}") );

	ws.close().await.expect_throw( "close" );
}
