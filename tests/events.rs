#![ allow( dead_code ) ]

wasm_bindgen_test_configure!( run_in_browser );



// What's tested:
//
// Tests send to an echo server which just bounces back all data.
//
// ✔ Verify close events are emitted.
// ✔ Dropping WsStream and WsMeta ends the event streams of observers.
// ✔ Events arrive in order at a bounded observer that is full.
//
use {
	futures::prelude::     { *               }                 ,
	futures::future::      {  select, Either }                 ,
	wasm_bindgen::prelude::{ *               }                 ,
	wasm_bindgen_test::{ *                                   } ,
	log::              { *                                   } ,
	ws_stream_wasm::   { *                                   } ,
	pharos::           {  Channel, ObserveConfig, Observable } ,
	// web_sys               :: { console::log_1 as dbg } ,
};


const URL: &str = "ws://127.0.0.1:3212";


// Verify close events are emitted.
//
#[ wasm_bindgen_test ]
//
async fn close_events()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: close_events" );
	let     (mut ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );
	let mut evts            = ws.observe( ObserveConfig::default() ).expect( "observe" );

	ws.close().await.expect_throw( "close ws" );

	assert!( evts.next().await.unwrap_throw().is_closing() );
	assert!( evts.next().await.unwrap_throw().is_closed()  );
}



// Resolves after ms milliseconds, with the setTimeout of the browser.
//
async fn sleep( ms: i32 )
{
	let promise = js_sys::Promise::new( &mut |resolve, _reject|
	{
		let set_timeout: js_sys::Function = js_sys::Reflect::get( &js_sys::global(), &"setTimeout".into() )

			.expect_throw( "get setTimeout" )
			.into();


		set_timeout.call2( &JsValue::NULL, &resolve, &ms.into() ).expect_throw( "call setTimeout" );
	});


	wasm_bindgen_futures::JsFuture::from( promise ).await.expect_throw( "sleep" );
}



// Dropping both WsStream and WsMeta ends the event streams of observers. Closing is the last event: the callbacks
// are gone, so the Closed event never arrives.
//
#[ wasm_bindgen_test ]
//
async fn drop_ends_events()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: drop_ends_events" );
	let     (mut ws, wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );
	let mut evts           = ws.observe( ObserveConfig::default() ).expect( "observe" );

	drop( wsio );
	drop( ws   );

	assert!( evts.next().await.unwrap_throw().is_closing() );

	match select( evts.next(), Box::pin(sleep(2_000)) ).await
	{
		Either::Left ( (evt, _) ) => assert!( evt.is_none(), "unexpected event: {evt:?}" ) ,
		Either::Right( _        ) => panic!( "the event stream didn't end" )               ,
	}
}



// Every event is sent from its own task. With a bounded observer that is full, Closed must still come after
// Closing.
//
#[ wasm_bindgen_test ]
//
async fn event_order_bounded()
{
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: event_order_bounded" );
	let     (mut ws, _wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );
	let mut evts            = ws.observe( ObserveConfig::from(Channel::Bounded(1)) ).expect( "observe" );

	// close waits for Closed, which waits until the observer has room, so close in another task.
	//
	wasm_bindgen_futures::spawn_local( async move
	{
		ws.close().await.expect_throw( "close ws" );
	});

	// Give both events time to be sent while the observer is full.
	//
	sleep(500).await;

	assert!( evts.next().await.unwrap_throw().is_closing() );
	assert!( evts.next().await.unwrap_throw().is_closed()  );
}
