wasm_bindgen_test_configure!( run_in_browser );



// What's tested:
//
// Uses ci/greeter.py on 127.0.0.1:3313, which sends a message right after the handshake.
//
// ✔ The first message from the server is received.
// ✔ Also when the task waiting in WsMeta::connect is woken through a macrotask (setTimeout), so other browser
//   tasks, like the message, run before connect returns. Executors that don't run tasks in microtasks do that,
//   eg. the one of wasm-bindgen-futures with atomics (https://github.com/najamelan/ws_stream_wasm/pull/18).
//
use
{
	futures           :: { future::{ select, Either }, task::{ waker, ArcWake }, StreamExt } ,
	std               :: { future::Future, pin::Pin, sync::Arc, task::{ Context, Poll }    } ,
	wasm_bindgen      :: { closure::Closure, JsCast, JsValue, UnwrapThrowExt               } ,
	wasm_bindgen_test :: { *                                                               } ,
	ws_stream_wasm    :: { *                                                               } ,
};


const URL: &str = "ws://127.0.0.1:3313";


fn set_timeout( f: impl FnOnce() + 'static, ms: i32 )
{
	let set_timeout: js_sys::Function =

		js_sys::Reflect::get( &js_sys::global(), &"setTimeout".into() ).expect_throw( "get setTimeout" ).into();


	let callback = Closure::once_into_js(f);

	set_timeout.call2( &JsValue::NULL, callback.unchecked_ref(), &ms.into() ).expect_throw( "call setTimeout" );
}



async fn sleep( ms: i32 )
{
	let (tx, rx) = futures::channel::oneshot::channel::<()>();

	set_timeout
	(
		move ||
		{
			let _ = tx.send(());
		},
		ms,
	);

	rx.await.expect_throw( "sleep" );
}


// Wakes the task from a setTimeout, so every wake up of the inner future goes through a macrotask.
//
struct DeferWake( std::task::Waker );


impl ArcWake for DeferWake
{
	fn wake_by_ref( arc: &Arc<Self> )
	{
		let waker = arc.0.clone();

		set_timeout( move || waker.wake(), 0 );
	}
}


struct Deferred<F>( Pin< Box<F> > );


impl<F: Future> Future for Deferred<F>
{
	type Output = F::Output;


	fn poll( mut self: Pin<&mut Self>, cx: &mut Context<'_> ) -> Poll<F::Output>
	{
		let     waker = waker( Arc::new(DeferWake(cx.waker().clone())) );
		let mut cx    = Context::from_waker( &waker );

		self.0.as_mut().poll( &mut cx )
	}
}



// The first message, or None if none arrives within a second.
//
async fn first_message( defer: bool ) -> Option<WsMessage>
{
	let connect = WsMeta::connect( URL, None );


	let (_ws, mut wsio) =

		if defer { Deferred( Box::pin(connect) ).await }
		else     { connect.await                       }.expect_throw( "connect" );


	match select( wsio.next(), Box::pin(sleep(1_000)) ).await
	{
		Either::Left ( (msg, _) ) => msg  ,
		Either::Right( _        ) => None ,
	}
}



#[ wasm_bindgen_test ]
//
async fn greeting_received()
{
	assert_eq!( first_message(false).await, Some(WsMessage::Binary(vec![0x51])) );
}


#[ wasm_bindgen_test ]
//
async fn greeting_received_macrotask_wake()
{
	assert_eq!( first_message(true).await, Some(WsMessage::Binary(vec![0x51])) );
}
