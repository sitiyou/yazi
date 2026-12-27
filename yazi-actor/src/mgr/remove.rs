use anyhow::Result;
use yazi_config::popup::ConfirmCfg;
use yazi_core::Ctx;
use yazi_fs::files::Files;
use yazi_macro::succ;
use yazi_parser::mgr::{RemoveDoForm, RemoveForm};
use yazi_proxy::{ConfirmProxy, MgrProxy};
use yazi_shared::{data::Data, url::AsUrl};

use crate::{Actor, act, confirm};

pub struct Remove;

impl Actor for Remove {
	type Form = RemoveForm;

	const NAME: &str = "remove";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		act!(mgr:escape_visual, cx)?;

		let targets: Files = cx.tab().target_files(form.hovered).cloned().collect();
		if targets.is_empty() {
			succ!();
		} else if form.force {
			return act!(mgr:remove_do, cx, RemoveDoForm { permanently: form.permanently, targets: targets.into() });
		}

		let cwd = cx.cwd().to_owned();
		let confirm = confirm!(
			cx,
			if form.permanently { ConfirmCfg::delete(&targets) } else { ConfirmCfg::trash(&targets) }
		)?;

		tokio::spawn(async move {
			if !confirm.future().await {
				return;
			}
			if let Some(warning) = ConfirmCfg::remove_outside(&targets, cwd.as_url(), form.permanently)
				&& !ConfirmProxy::show(warning).await
			{
				return;
			}

			MgrProxy::remove_do(form.permanently, targets);
		});
		succ!();
	}
}
