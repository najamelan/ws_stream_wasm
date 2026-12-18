wasm_bindgen_test_configure!( run_in_browser );



// What's tested:
//
// The echo server answers a close frame with the same code, so the code in the CloseEvent is the one we sent.
//
// ✔ WsMeta::close sends close code 1000 (normal closure).
// ✔ Closing WsStream as a Sink sends close code 1000.
// ✔ Closing the AsyncWrite from into_io sends close code 1000.
//
// Dropping WsStream sends 1000 too, but the callbacks are gone by then, so we can't see the CloseEvent.
//
use
{
	futures           :: { AsyncWriteExt, SinkExt, StreamExt } ,
	pharos            :: { Filter, Observable, ObserveConfig } ,
	wasm_bindgen      :: { UnwrapThrowExt                    } ,
	wasm_bindgen_test :: { *                                 } ,
	ws_stream_wasm    :: { *                                 } ,
};


const URL: &str = "ws://127.0.0.1:3212";


fn closed_events( ws: &mut WsMeta ) -> pharos::Events<WsEvent>
{
	ws.observe( ObserveConfig::from(Filter::Pointer(WsEvent::is_closed)) ).expect_throw( "observe" )
}


fn code( evt: Option<WsEvent> ) -> u16
{
	match evt
	{
		Some( WsEvent::Closed(e) ) => e.code                                 ,
		other                      => panic!( "expected Closed: {other:?}" ) ,
	}
}


#[ wasm_bindgen_test ]
//
async fn close_sends_normal()
{
	let (ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "connect" );
	let evt         = ws.close().await.expect_throw( "close" );

	assert_eq!( evt.code, 1000 );
}


#[ wasm_bindgen_test ]
//
async fn sink_close_sends_normal()
{
	let     (mut ws, mut wsio) = WsMeta::connect( URL, None ).await.expect_throw( "connect" );
	let mut evts               = closed_events( &mut ws );

	SinkExt::close( &mut wsio ).await.expect_throw( "close" );

	assert_eq!( code(evts.next().await), 1000 );
}


#[ wasm_bindgen_test ]
//
async fn async_write_close_sends_normal()
{
	let     (mut ws, wsio) = WsMeta::connect( URL, None ).await.expect_throw( "connect" );
	let mut evts           = closed_events( &mut ws );
	let mut io             = wsio.into_io();

	AsyncWriteExt::close( &mut io ).await.expect_throw( "close" );

	assert_eq!( code(evts.next().await), 1000 );
}
