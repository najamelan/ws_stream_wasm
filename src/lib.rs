#![ cfg_attr( nightly, feature(doc_cfg)                                   ) ]
#![ doc = include_str!( "../README.md" )                                    ]
#![ doc     ( html_root_url = "https://docs.rs/ws_stream_wasm"            ) ]
#![ forbid  ( unsafe_code                                                 ) ]
#![ allow   ( clippy::suspicious_else_formatting, clippy::needless_return ) ]

#![ warn
(
	missing_debug_implementations ,
	missing_docs                  ,
	nonstandard_style             ,
	rust_2018_idioms              ,
	trivial_casts                 ,
	trivial_numeric_casts         ,
	unused_extern_crates          ,
	unused_qualifications         ,
	single_use_lifetimes          ,
	unreachable_pub               ,
	variant_size_differences      ,
)]

mod error        ;
mod ws_event     ;
mod ws_message   ;
mod ws_meta      ;
mod ws_state     ;
mod ws_stream    ;
mod ws_stream_io ;

pub use
{
	error        :: { WsErr               } ,
	ws_event     :: { CloseEvent, WsEvent } ,
	ws_message   :: { WsMessage           } ,
	ws_meta      :: { WsMeta              } ,
	ws_state     :: { WsState             } ,
	ws_stream    :: { WsStream            } ,
	ws_stream_io :: { WsStreamIo          } ,
};



mod import
{
	pub(crate) use
	{
		async_io_stream      :: { IoStream                                                                 } ,
		futures              :: { prelude::{ Sink, Stream }, ready, FutureExt, StreamExt                   } ,
		js_sys               :: { Array, ArrayBuffer, Reflect, Uint8Array                                  } ,
		pharos               :: { Events, Filter, Observable, ObserveConfig, PharErr, SharedPharos         } ,
		send_wrapper         :: { SendWrapper                                                              } ,
		std                  :: { cell::RefCell, collections::VecDeque, convert::{ TryFrom, TryInto }, fmt } ,
		std                  :: { future::Future, io, pin::Pin, rc::Rc, task::{ Context, Poll, Waker }     } ,
		thiserror            :: { Error                                                                    } ,
		wasm_bindgen         :: { closure::Closure, JsCast, JsValue, UnwrapThrowExt                        } ,
		wasm_bindgen_futures :: { spawn_local                                                              } ,
		web_sys              :: { *, BinaryType, Blob, CloseEvent as JsCloseEvt, WebSocket                 } ,
	};
}


use import::*;


/// Close code 1000 (normal closure) from RFC 6455, sent when closing without a code. Without one, the remote sees
/// 1005 (no status received).
//
pub(crate) const NORMAL_CLOSURE: u16 = 1000;


/// Helper function to reduce code bloat
//
pub(crate) fn notify( pharos: SharedPharos<WsEvent>, evt: WsEvent )
{
	let notify = async move
	{
		pharos

			.notify(evt)
			.await
			.map_err( |e| unreachable!( "{:?}", e ) )
			.unwrap(); // only happens if we closed it.
	};


	spawn_local( notify );
}
