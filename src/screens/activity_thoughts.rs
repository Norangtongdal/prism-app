//! Private thought-record Activity tab with read/edit/delete flows.
use {
  crate::{
    api,
    records::{ActivityTabs, Load, thought_date},
    screens::states::{ConfirmDialog, DialogTone},
    types::{Screen, ThoughtAnswer, ThoughtPayload, ThoughtRecord},
  },
  super::thought_record_v2::{self, Step1Source, V2Form},
  leptos::{prelude::*, task::spawn_local},
};

fn should_apply_step1_source(editing: bool, current_record_id: Option<i64>, requested_record_id: i64) -> bool {
  editing && current_record_id == Some(requested_record_id)
}

fn answer_label(answer: &Option<ThoughtAnswer>) -> String {
  answer
    .as_ref()
    .map(|item| item.value.clone())
    .unwrap_or_else(|| "아직 모르겠어요".into())
}

fn clock(seconds: i64) -> String {
  let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(seconds as f64 * 1000.0));
  format!("{:02}:{:02}", date.get_hours(), date.get_minutes())
}

const MAX_CUSTOM_CHARS: usize = 120;
const MAX_REASON_CHARS: usize = 500;

/// Where `open_issue` should fetch the linked article from: the record's own
/// article, otherwise the issue's first article, otherwise nothing to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IssueTarget {
  Article(i64),
  Issue(i64),
  Unavailable,
}

/// The leave prompt must not outlive the draft it guards: once editing ends
/// (saved, deleted, or discarded) there is no draft left to protect, so the
/// pending destination is dropped instead of leaving a stale dialog open.
fn leave_prompt_destination(editing: bool, pending: Option<Screen>) -> Option<Screen> {
  if editing { pending } else { None }
}

/// Q3 chips for the edit view: the issue's AI concerns, plus the record's saved
/// choice when the concerns no longer list it, so the current answer stays visible
/// and re-saves unchanged (prism-api accepts the stored choice on update).
fn q3_chip_options(concerns: &[String], saved: Option<&ThoughtAnswer>) -> Vec<String> {
  let mut options = concerns.to_vec();
  if let Some(answer) = saved.filter(|answer| {
    answer.kind == "choice" && answer.value != "아직 모르겠어요" && !options.contains(&answer.value)
  }) {
    options.push(answer.value.clone());
  }
  options
}

fn issue_target(article_id: Option<i64>, issue_id: Option<i64>) -> IssueTarget {
  match (article_id, issue_id) {
    (Some(article_id), _) => IssueTarget::Article(article_id),
    (None, Some(issue_id)) => IssueTarget::Issue(issue_id),
    (None, None) => IssueTarget::Unavailable,
  }
}

/// Client-side guard before `PATCH /v1/me/thoughts/:id`. Mirrors the API
/// contract (prism-api `core/activity.ts:validateThoughtInput`): an answer must
/// be non-empty and ≤120 chars, and the reason ≤500 chars. Like the M01 buffer
/// flow, q1/q3 must resolve so a save cannot silently clear them.
fn validate_thought_edit(q1: &Option<ThoughtAnswer>, q2: &str, q3: &Option<ThoughtAnswer>) -> Result<(), &'static str> {
  let answered = |answer: &Option<ThoughtAnswer>| {
    answer
      .as_ref()
      .is_some_and(|item| !item.value.trim().is_empty() && item.value.chars().count() <= MAX_CUSTOM_CHARS)
  };
  if !answered(q1) {
    return Err("이 이슈에서 가장 중요하게 보는 점을 선택하거나 1~120자로 입력해 주세요.");
  }
  if q2.chars().count() > MAX_REASON_CHARS {
    return Err("그렇게 생각하는 이유는 500자 이내로 입력해 주세요.");
  }
  if !answered(q3) {
    return Err("다른 입장에서 우려하는 점을 선택하거나 1~120자로 입력해 주세요.");
  }
  Ok(())
}

#[component]
pub fn ThoughtsActivity(
  screen: RwSignal<Screen>,
  token: RwSignal<Option<String>>,
  selected: RwSignal<Option<crate::types::Article>>,
  /// Issue-target records open the detail screen by real issue id;
  /// article-only records clear it so the fallback scan is used.
  selected_issue: RwSignal<Option<i64>>,
  #[prop(optional)] dirty: Option<RwSignal<bool>>,
  #[prop(optional)] leave_to: Option<RwSignal<Option<Screen>>>,
  positions: RwSignal<[i32; 3]>,
) -> impl IntoView {
  let records = RwSignal::new(Load::<Vec<ThoughtRecord>>::Loading);
  let detail = RwSignal::new(None::<ThoughtRecord>);
  let editing = RwSignal::new(false);
  let q1 = RwSignal::new(None::<ThoughtAnswer>);
  let q2 = RwSignal::new(String::new());
  let q3 = RwSignal::new(None::<ThoughtAnswer>);
  let q1_custom_mode = RwSignal::new(false);
  let q3_custom_mode = RwSignal::new(false);
  let q1_custom = RwSignal::new(String::new());
  let q3_custom = RwSignal::new(String::new());
  let retry = RwSignal::new(0_u32);
  let generation = RwSignal::new(0_u64);
  let saving = RwSignal::new(false);
  let error = RwSignal::new(String::new());
  let delete_open = RwSignal::new(false);
  let toast = RwSignal::new(String::new());
  // v2 records (`thought_v2`) use their own editor and payload; legacy records keep the fields above.
  let v2_form = V2Form::new();
  // The issue's AI step-1 question and choices, fetched when the v2 editor opens.
  let v2_source = RwSignal::new(None::<Step1Source>);
  // Spec 9-4: the toast dismisses itself after the shared 2–3 second window.
  crate::components::toast::auto_clear_message(toast);
  #[cfg(debug_assertions)]
  let fixture = crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::activity_fixture);
  #[cfg(debug_assertions)]
  if let Some(fixture) = fixture {
    if let Some(record) = thought_fixture(fixture) {
      records.set(Load::Ready(vec![record.clone()]));
      if matches!(fixture, crate::debug::ActivityFixture::ThoughtV2Read | crate::debug::ActivityFixture::ThoughtV2Edit) {
        detail.set(Some(record.clone()));
      }
      if fixture == crate::debug::ActivityFixture::ThoughtV2Edit {
        editing.set(true);
        if let Some(saved) = record.thought_v2.as_ref() {
          v2_form.load(saved);
        }
        v2_source.set(Some(Step1Source {
          question: "AI 안경을 이용한 부정행위 문제에서 가장 신경 쓰이는 부분은 무엇인가요?".into(),
          options:  vec!["생활 방식 변화".into(), "비용 부담".into(), "일정 변화".into(), "지원 여부".into()],
        }));
      }
      if matches!(
        fixture,
        crate::debug::ActivityFixture::ThoughtRead
          | crate::debug::ActivityFixture::ThoughtEdit
          | crate::debug::ActivityFixture::ThoughtCustom
          | crate::debug::ActivityFixture::ThoughtSaving
          | crate::debug::ActivityFixture::ThoughtFailed
      ) {
        detail.set(Some(record.clone()));
      }
      if matches!(
        fixture,
        crate::debug::ActivityFixture::ThoughtEdit
          | crate::debug::ActivityFixture::ThoughtCustom
          | crate::debug::ActivityFixture::ThoughtSaving
          | crate::debug::ActivityFixture::ThoughtFailed
      ) {
        editing.set(true);
        q1.set(record.q1.clone());
        q2.set(record.q2_text.clone().unwrap_or_default());
        q3.set(record.q3.clone());
        q1_custom_mode.set(fixture == crate::debug::ActivityFixture::ThoughtCustom);
        q3_custom_mode.set(fixture == crate::debug::ActivityFixture::ThoughtCustom);
        if fixture == crate::debug::ActivityFixture::ThoughtCustom {
          q1_custom.set("주말 장보기 동선".into());
          q1.set(Some(ThoughtAnswer {
            kind:  "custom".into(),
            value: "주말 장보기 동선".into(),
          }));
          q3_custom.set("주말 장보기 동선".into());
          q3.set(Some(ThoughtAnswer {
            kind:  "custom".into(),
            value: "주말 장보기 동선".into(),
          }));
        }
        if fixture == crate::debug::ActivityFixture::ThoughtSaving {
          saving.set(true);
        }
        if fixture == crate::debug::ActivityFixture::ThoughtFailed {
          error.set("저장하지 못했어요. 입력한 내용은 그대로 있어요.".into());
        }
      }
    } else if fixture == crate::debug::ActivityFixture::ThoughtsEmpty {
      records.set(Load::Ready(Vec::new()));
    }
  }

  Effect::new(move |_| {
    let _ = retry.get();
    #[cfg(debug_assertions)]
    if fixture.is_some() {
      return;
    }
    let credential = token.get();
    generation.update(|value| *value = value.wrapping_add(1));
    let run = generation.get_untracked();
    records.set(Load::Loading);
    detail.set(None);
    let Some(credential) = credential else {
      records.set(Load::Ready(Vec::new()));
      return;
    };
    spawn_local(async move {
      let result = api::fetch_thoughts(&credential).await;
      if run == generation.get_untracked() && token.get_untracked().as_deref() == Some(credential.as_str()) {
        records.set(
          result
            .map(|items| items.items)
            .map_or_else(Load::Failed, Load::Ready),
        );
      }
    });
  });

  Effect::new(move |_| {
    let changed = editing.get()
      && detail.get().is_some_and(|record| {
        if let Some(saved) = record.thought_v2.as_ref() {
          return v2_form.changed_from(saved);
        }
        q1.get() != record.q1
          || q2.get()
            != record
              .q2_text
              .clone()
              .unwrap_or_else(|| record.body.clone())
          || q3.get() != record.q3
      });
    if let Some(signal) = dirty {
      signal.set(changed);
    }
  });

  let navigate = Callback::new(move |target: Screen| {
    if dirty.is_some_and(|signal| signal.get_untracked()) {
      if let Some(destination) = leave_to {
        destination.set(Some(target));
      }
    } else {
      screen.set(target);
    }
  });
  // A save or delete that finishes while the leave prompt is open clears the
  // pending destination, so the dialog cannot outlive the draft.
  Effect::new(move |_| {
    if let Some(destination) = leave_to {
      destination.set(leave_prompt_destination(
        editing.get(),
        destination.get_untracked(),
      ));
    }
  });
  let begin_edit = move |record: ThoughtRecord| {
    if let Some(saved) = record.thought_v2.as_ref() {
      v2_form.load(saved);
      v2_source.set(None);
      if let (Some(issue_id), Some(credential)) = (record.issue_id, token.get_untracked()) {
        let record_id = record.id;
        spawn_local(async move {
          if let Ok(issue) = api::fetch_issue(issue_id, Some(credential.as_str())).await {
            // Ignore a slower response after the editor has moved to another record.
            if should_apply_step1_source(editing.get_untracked(), detail.get_untracked().map(|current| current.id), record_id) {
              let source = issue.briefing.and_then(|briefing| briefing.thought_start).map(|start| Step1Source {
                question: start.question,
                options:  start.issues,
              });
              v2_source.set(source);
            }
          }
        });
      }
    }
    q1.set(record.q1.clone());
    q1_custom_mode.set(
      record
        .q1
        .as_ref()
        .is_some_and(|answer| answer.kind == "custom"),
    );
    q1_custom.set(
      record
        .q1
        .as_ref()
        .filter(|answer| answer.kind == "custom")
        .map(|answer| answer.value.clone())
        .unwrap_or_default(),
    );
    q2.set(
      record
        .q2_text
        .clone()
        .unwrap_or_else(|| record.body.clone()),
    );
    q3.set(record.q3.clone());
    q3_custom_mode.set(
      record
        .q3
        .as_ref()
        .is_some_and(|answer| answer.kind == "custom"),
    );
    q3_custom.set(
      record
        .q3
        .as_ref()
        .filter(|answer| answer.kind == "custom")
        .map(|answer| answer.value.clone())
        .unwrap_or_default(),
    );
    error.set(String::new());
    editing.set(true);
  };

  let save_edit = Callback::new(move |()| {
    let Some(record) = detail.get_untracked() else {
      return;
    };
    let Some(credential) = token.get_untracked() else {
      screen.set(Screen::Login);
      return;
    };
    if let Some(saved) = record.thought_v2.clone() {
      // v2 records send only the complete v2 payload; a legacy payload is rejected by the API.
      let Some(issue_id) = record.issue_id else {
        v2_form.error.set("연결된 이슈를 찾지 못해 저장할 수 없어요.".into());
        return;
      };
      let payload = match thought_record_v2::save_payload(issue_id, &saved, v2_form) {
        Ok(payload) => payload,
        Err(message) => {
          v2_form.error.set(message.into());
          return;
        },
      };
      v2_form.saving.set(true);
      v2_form.error.set(String::new());
      spawn_local(async move {
        let result = api::update_thought_v2(record.id, &payload, &credential).await;
        v2_form.saving.set(false);
        match result {
          Ok(updated) => {
            detail.set(Some(updated.clone()));
            records.update(|state| {
              if let Load::Ready(items) = state {
                if let Some(index) = items.iter().position(|item| item.id == updated.id) {
                  items[index] = updated;
                }
              }
            });
            editing.set(false);
            if let Some(signal) = dirty {
              signal.set(false);
            }
            toast.set("생각 기록을 저장했어요".into());
          },
          Err(_) => v2_form.error.set("저장하지 못했어요. 입력한 내용은 그대로 있어요.".into()),
        }
      });
      return;
    }
    // The structured path must not send an invalid or silently cleared
    // answer; the legacy path only carries the body.
    if record.issue_id.is_some() {
      if let Err(message) = validate_thought_edit(
        &q1.get_untracked(),
        &q2.get_untracked(),
        &q3.get_untracked(),
      ) {
        error.set(message.into());
        return;
      }
    }
    saving.set(true);
    error.set(String::new());
    spawn_local(async move {
      let result = if let Some(issue_id) = record.issue_id {
        let payload = ThoughtPayload {
          issue_id,
          q1: q1.get_untracked(),
          q2_text: q2.get_untracked(),
          q3: q3.get_untracked().unwrap_or(ThoughtAnswer {
            kind:  "choice".into(),
            value: "아직 모르겠어요".into(),
          }),
        };
        api::update_thought(record.id, &payload, &credential).await
      } else {
        api::update_legacy_thought(record.id, &q2.get_untracked(), &credential).await
      };
      saving.set(false);
      match result {
        Ok(updated) => {
          detail.set(Some(updated.clone()));
          records.update(|state| {
            if let Load::Ready(items) = state {
              if let Some(index) = items.iter().position(|item| item.id == updated.id) {
                items[index] = updated;
              }
            }
          });
          editing.set(false);
          if let Some(signal) = dirty {
            signal.set(false);
          }
          toast.set("생각 기록을 저장했어요".into());
        },
        Err(_) => error.set("저장하지 못했어요. 입력한 내용은 그대로 있어요.".into()),
      }
    });
  });

  let delete_record = move || {
    let Some(record) = detail.get_untracked() else {
      return;
    };
    let Some(credential) = token.get_untracked() else {
      screen.set(Screen::Login);
      return;
    };
    delete_open.set(false);
    saving.set(true);
    spawn_local(async move {
      match api::delete_thought(record.id, &credential).await {
        Ok(()) => {
          saving.set(false);
          detail.set(None);
          editing.set(false);
          records.update(|state| {
            if let Load::Ready(items) = state {
              items.retain(|item| item.id != record.id);
            }
          });
          toast.set("생각 기록을 삭제했어요".into());
        },
        Err(message) => {
          saving.set(false);
          error.set(message);
        },
      }
    });
  };

  let open_issue = move |record: ThoughtRecord| {
    let target = issue_target(record.article_id, record.issue_id);
    error.set(String::new());
    // Article-target records keep the legacy path: seed the article and
    // clear the carried id so the detail screen uses its fallback scan.
    // Issue-target records carry a real issue id and open by id directly,
    // with no seed article of their own.
    match target {
      IssueTarget::Issue(issue_id) => {
        selected.set(None);
        selected_issue.set(Some(issue_id));
        navigate.run(Screen::Briefing);
      },
      IssueTarget::Article(article_id) => {
        selected_issue.set(None);
        let selected_for_open = selected;
        spawn_local(async move {
          match api::request::<crate::types::Article>(
            "GET",
            &format!("/v1/articles/{article_id}"),
            None,
            None::<&()>,
          )
          .await
          {
            Ok(article) => {
              selected_for_open.set(Some(article));
              navigate.run(Screen::Briefing);
            },
            Err(message) => error.set(message),
          }
        });
      },
      IssueTarget::Unavailable => error.set("연결된 이슈를 찾지 못했어요.".into()),
    }
  };

  let list_view = move || {
    match records.get() {
        Load::Loading => view! { <p role="status" aria-busy="true">"생각 기록을 불러오는 중…"</p> }.into_any(),
        Load::Failed(message) => view! { <div role="alert"><p>{message}</p><button type="button" on:click=move |_| retry.update(|value| *value = value.wrapping_add(1))>"다시 시도"</button></div> }.into_any(),
        Load::Ready(items) if items.is_empty() => crate::records::empty_state("아직 남긴 생각 기록이 없어요", "이슈 상세에서 '내 생각 정리하기'로\n나만 보는 기록을 남길 수 있어요.", "이슈 둘러보기", screen, Screen::Home),
        Load::Ready(items) => view! { <ul class="activity-thought-list">{items.into_iter().map(|record| {
            let open_record = record.clone();
            let preview = record.q2_text.clone().unwrap_or_else(|| record.body.clone());
            let edited = record.updated_at > record.created_at;
            let date = thought_date(if edited { record.updated_at } else { record.created_at });
            let draft = record.mode == "comment_draft";
            view! { <li><button type="button" class="activity-thought-item" on:click=move |_| detail.set(Some(open_record.clone()))>
                <span class=if draft { "badge-private is-brand" } else { "badge-private" }>
                    {if draft { "댓글 초안으로 씀" } else { "비공개" }}
                </span><strong>{record.title}</strong><p>{preview}</p>
                <time>{if edited { format!("{date} · 수정됨") } else { date }}</time>
            </button></li> }
        }).collect_view()}</ul> }.into_any(),
    }
  };

  let detail_view = move || {
    detail.get().map(|record| {
        let issue = record.clone();
        let read_only = !editing.get();
        view! { <section class="thought-record-detail">
            <header><button type="button" class="text-button" on:click=move |_| { if editing.get() { navigate.run(Screen::Thoughts); } else { detail.set(None); } }>"‹ 목록"</button>
                <h2>{if editing.get() { "생각 기록 수정" } else { "생각 기록" }}</h2>
                <span class=if record.mode == "comment_draft" { "badge-private is-brand" } else { "badge-private" }>
                    {if record.mode == "comment_draft" { "댓글 초안으로 씀" } else { "비공개" }}
                </span></header>
            <article class="thought-linked-issue"><span>"연결된 이슈"</span><strong>{record.title.clone()}</strong>
                <button type="button" class="text-button" on:click=move |_| open_issue(issue.clone())>"이슈 다시 보기"</button></article>
            {if read_only { view! { <>
                <p class="thought-record-date">{format!("{} 작성 · {} 수정", thought_date(record.created_at), clock(record.updated_at))}</p>
                {match record.thought_v2.as_ref() {
                    Some(flow) => thought_record_v2::read_view(flow),
                    None => view! { <>
                        <section class="thought-answer"><h3>"이 이슈에서 가장 중요하게 보는 점은 무엇인가요?"</h3><p>{answer_label(&record.q1)}</p></section>
                        <section class="thought-answer"><h3>"그렇게 생각하는 이유는 무엇인가요?"</h3><p>{record.q2_text.clone().unwrap_or_else(|| record.body.clone())}</p></section>
                        <section class="thought-answer"><h3>"다른 입장에서는 어떤 점을 우려할까요?"</h3><p>{answer_label(&record.q3)}</p></section>
                    </> }.into_any(),
                }}
                <footer><button type="button" class="prism-button prism-button--danger" on:click=move |_| delete_open.set(true)>"삭제"</button>
                    <button type="button" class="prism-button prism-button--primary" on:click=move |_| begin_edit(record.clone())>"수정하기"</button></footer>
            </> }.into_any() } else if let Some(saved) = record.thought_v2.clone() {
                thought_record_v2::edit_view(saved, v2_form, v2_source, save_edit)
            } else { edit_view(ThoughtEditContext { record:record.clone(), q1, q2, q3, q1_custom_mode, q1_custom, q3_custom_mode, q3_custom, saving, error }, save_edit) }}
        </section> }
    })
  };

  view! { <section class="page activity">
      <h1>"내 활동"</h1>
      <ActivityTabs screen=screen current=Screen::Thoughts on_navigate=navigate/>
      <crate::records::ActivityScrollPane index=2 positions=positions>
      {move || if token.get().is_none() { crate::records::empty_state("로그인하고 내 활동을 모아보세요", "저장한 이슈와 내 댓글, 생각 기록을 한곳에서 볼 수 있어요.", "로그인하기", screen, Screen::Login) }
          else if let Some(selected) = detail_view() { selected.into_any() } else { list_view() }}
      </crate::records::ActivityScrollPane>
      {move || if !toast.get().is_empty() { view! { <div class="toast" role="status">{toast.get()}<button type="button" on:click=move |_| toast.set(String::new())>"닫기"</button></div> }.into_any() } else { view! { <span></span> }.into_any() }}
      {move || if !error.get().is_empty() && !editing.get() { view! { <p class="inline-alert" role="alert">{error.get()}</p> }.into_any() } else { view! { <span></span> }.into_any() }}
      <ConfirmDialog open=Signal::derive(move || delete_open.get()) id="thought-delete" tone=DialogTone::Danger pending=Signal::derive(move || saving.get())
          title="생각 기록을 삭제할까요?" message="삭제한 생각 기록은 되돌릴 수 없어요." confirm_label="삭제" cancel_label="취소"
          on_confirm=Callback::new(move |()| delete_record()) on_cancel=Callback::new(move |()| delete_open.set(false))/>
      <ConfirmDialog open=Signal::derive(move || leave_to.and_then(|state| state.get()).is_some()) id="thought-leave" tone=DialogTone::Confirm pending=Signal::derive(move || saving.get())
          title="작성 중인 내용이 있어요" message="이 화면을 나가면 수정 중인 내용이 사라져요." confirm_label="나가기" cancel_label="계속 작성"
          on_confirm=move |()| { editing.set(false); if let Some(signal)=dirty { signal.set(false); }
              if let Some(destination)=leave_to { if let Some(target)=destination.get_untracked() { destination.set(None); screen.set(target); } } }
          on_cancel=move |()| if let Some(destination)=leave_to { destination.set(None); }/>
  </section> }
}

#[cfg(debug_assertions)]
fn thought_fixture(fixture: crate::debug::ActivityFixture) -> Option<ThoughtRecord> {
  use crate::debug::ActivityFixture as F;
  if matches!(fixture, F::ThoughtV2Read | F::ThoughtV2Edit) {
    return Some(ThoughtRecord {
      id:         2202,
      issue_id:   Some(91201),
      article_id: None,
      q1:         None,
      q2_text:    Some("v2 이유 샘플".into()),
      q3:         None,
      body:       "수정 전 정리 초안이에요.".into(),
      created_at: 1_792_316_400,
      updated_at: 1_792_316_400,
      title:      "사진 있는 이슈".into(),
      q1_options: Vec::new(),
      q3_options: Vec::new(),
      is_private: true,
      mode: "private".into(),
      draft_source: Some("ai".into()),
      draft_form: Some(2),
      thought_v2: Some(crate::types::ThoughtFlowV2 {
        answers: crate::types::ThoughtFlowAnswers {
          step1: ThoughtAnswer { kind: "choice".into(), value: "생활 방식 변화".into() },
          step2: crate::types::ThoughtStep2Answer { keywords: vec!["기준".into()], text: "v2 이유 샘플".into(), clue: None },
          step3: crate::types::ThoughtStep3Answer { keywords: vec!["설명".into()], text: "v2 근거 샘플".into(), clue: None },
        },
        draft: "수정 전 정리 초안이에요.".into(),
      }),
    });
  }
  matches!(
    fixture,
    F::ThoughtRead | F::ThoughtEdit | F::ThoughtCustom | F::ThoughtSaving | F::ThoughtFailed | F::Thoughts
  )
  .then(|| ThoughtRecord {
    id:         2201,
    issue_id:   Some(90),
    article_id: Some(901),
    q1:         Some(ThoughtAnswer {
      kind:  "choice".into(),
      value: "이동 편의".into(),
    }),
    q2_text:    Some("대체 이동 수단과 접근성을 함께 살펴봐야 해요.".into()),
    q3:         Some(ThoughtAnswer {
      kind:  "choice".into(),
      value: "주변 도로 혼잡".into(),
    }),
    body:       "대체 이동 수단과 접근성을 함께 살펴봐야 해요.".into(),
    created_at: 1_792_316_400,
    updated_at: 1_792_404_000,
    title:      "주말 도심 차량 통행 제한 검토".into(),
    q1_options: vec!["이동 편의".into(), "대기질 개선".into(), "지역 상권".into()],
    q3_options: vec!["상권 위축".into(), "주변 도로 혼잡".into()],
    is_private: true,
    mode: String::new(),
    draft_source: None,
    draft_form: None,
    thought_v2: None,
  })
}

#[derive(Clone)]
struct ThoughtEditContext {
  record:         ThoughtRecord,
  q1:             RwSignal<Option<ThoughtAnswer>>,
  q2:             RwSignal<String>,
  q3:             RwSignal<Option<ThoughtAnswer>>,
  q1_custom_mode: RwSignal<bool>,
  q1_custom:      RwSignal<String>,
  q3_custom_mode: RwSignal<bool>,
  q3_custom:      RwSignal<String>,
  saving:         RwSignal<bool>,
  error:          RwSignal<String>,
}

fn edit_view(context: ThoughtEditContext, on_save: Callback<()>) -> AnyView {
  let ThoughtEditContext {
    record,
    q1,
    q2,
    q3,
    q1_custom_mode,
    q1_custom,
    q3_custom_mode,
    q3_custom,
    saving,
    error,
  } = context;
  let options = record.q1_options.clone();
  view! { <div class="thought-edit-form">
        <section><h3>"이 이슈에서 가장 중요하게 보는 점은 무엇인가요?"</h3><div class="thought-buffer-chips">
            {options.into_iter().map(|value| { let name=value.clone(); let selected=value.clone(); view! { <button type="button" class=move || if q1.get().as_ref().is_some_and(|answer| answer.value==name) { "thought-chip is-selected" } else { "thought-chip" }
                on:click=move |_| { q1.set(Some(ThoughtAnswer {kind:"choice".into(),value:selected.clone()})); q1_custom_mode.set(false); }>{value}</button> } }).collect_view()}
            <button type="button" class=move || if q1.get().as_ref().is_some_and(|answer| answer.value=="아직 모르겠어요") { "thought-chip is-selected" } else { "thought-chip" }
                on:click=move |_| { q1.set(Some(ThoughtAnswer {kind:"choice".into(),value:"아직 모르겠어요".into()})); q1_custom_mode.set(false); } >"아직 모르겠어요"</button>
            <button type="button" on:click=move |_| { q1_custom_mode.set(true); q1.set(None); } >"직접 입력"</button></div>
            {move || if q1_custom_mode.get() { view! { <input maxlength="80" prop:value=move || q1_custom.get() on:input=move |event| { let value=event_target_value(&event); q1.set(Some(ThoughtAnswer {kind:"custom".into(),value:value.clone()})); q1_custom.set(value); }/> }.into_any() } else { view! { <span></span> }.into_any() }}
        </section>
        <section><h3>"그렇게 생각하는 이유는 무엇인가요?"</h3><textarea maxlength="500" prop:value=move || q2.get() on:input=move |event| q2.set(event_target_value(&event))></textarea><small>{move || format!("{} / 500", q2.get().chars().count())}</small></section>
        <section><h3>"다른 입장에서는 어떤 점을 우려할까요?"</h3><div class="thought-buffer-chips">{q3_chip_options(&record.q3_options, record.q3.as_ref()).into_iter().map(|value| { let name=value.clone(); let selected=value.clone(); view! { <button type="button" class=move || if q3.get().as_ref().is_some_and(|answer| answer.value==name) { "thought-chip is-selected" } else { "thought-chip" }
            on:click=move |_| { q3.set(Some(ThoughtAnswer {kind:"choice".into(),value:selected.clone()})); q3_custom_mode.set(false); }>{value}</button> } }).collect_view()}
            <button type="button" class=move || if q3.get().as_ref().is_some_and(|answer| answer.value=="아직 모르겠어요") { "thought-chip is-selected" } else { "thought-chip" }
                on:click=move |_| { q3.set(Some(ThoughtAnswer {kind:"choice".into(),value:"아직 모르겠어요".into()})); q3_custom_mode.set(false); } >"아직 모르겠어요"</button>
            <button type="button" on:click=move |_| { q3_custom_mode.set(true); q3.set(None); } >"직접 입력"</button></div>
            {move || if q3_custom_mode.get() { view! { <input maxlength="80" prop:value=move || q3_custom.get() on:input=move |event| { let value=event_target_value(&event); q3.set(Some(ThoughtAnswer {kind:"custom".into(),value:value.clone()})); q3_custom.set(value); }/> }.into_any() } else { view! { <span></span> }.into_any() }}
        </section>
        <p class="form-error" role="alert">{move || error.get()}</p>
        <button type="button" class="prism-button prism-button--primary" disabled=move || saving.get() on:click=move |_| on_save.run(())>{move || if saving.get() { "처리 중" } else { "저장" }}</button>
    </div> }.into_any()
}

#[cfg(test)]
mod tests {
  use {
    super::{IssueTarget, issue_target, leave_prompt_destination, q3_chip_options, should_apply_step1_source, validate_thought_edit},
    crate::types::{Screen, ThoughtAnswer},
  };

  #[test]
  fn q3_chip_options_keep_a_saved_choice_outside_the_concerns() {
    let concerns = vec!["도로 혼잡".to_owned()];
    let saved = ThoughtAnswer {
      kind:  "choice".into(),
      value: "상권 위축".into(),
    };
    assert_eq!(
      q3_chip_options(&concerns, Some(&saved)),
      vec!["도로 혼잡".to_owned(), "상권 위축".to_owned()]
    );
    let custom = ThoughtAnswer {
      kind:  "custom".into(),
      value: "직접 입력한 우려".into(),
    };
    assert_eq!(q3_chip_options(&concerns, Some(&custom)), concerns);
    assert_eq!(q3_chip_options(&concerns, None), concerns);
  }

  #[test]
  fn leave_prompt_closes_once_editing_ends() {
    assert_eq!(
      leave_prompt_destination(true, Some(Screen::Home)),
      Some(Screen::Home)
    );
    assert_eq!(leave_prompt_destination(false, Some(Screen::Home)), None);
    assert_eq!(leave_prompt_destination(false, None), None);
  }

  #[test]
  fn stale_step1_source_response_only_applies_to_the_current_record() {
    assert!(should_apply_step1_source(true, Some(7), 7));
    assert!(!should_apply_step1_source(true, Some(8), 7));
    assert!(!should_apply_step1_source(false, Some(7), 7));
    assert!(!should_apply_step1_source(true, None, 7));
  }

  fn choice(value: &str) -> Option<ThoughtAnswer> {
    Some(ThoughtAnswer {
      kind:  "choice".into(),
      value: value.into(),
    })
  }

  #[test]
  fn issue_target_prefers_the_linked_article_then_the_issue() {
    assert_eq!(issue_target(Some(7), Some(9)), IssueTarget::Article(7));
    assert_eq!(issue_target(None, Some(9)), IssueTarget::Issue(9));
    assert_eq!(issue_target(None, None), IssueTarget::Unavailable);
  }

  #[test]
  fn thought_edit_rejects_missing_or_empty_answers() {
    assert!(validate_thought_edit(&choice("이동 편의"), "이유", &choice("주변 도로 혼잡")).is_ok());
    assert!(validate_thought_edit(&None, "이유", &choice("주변 도로 혼잡")).is_err());
    assert!(validate_thought_edit(&choice("이동 편의"), "이유", &None).is_err());
    assert!(
      validate_thought_edit(
        &Some(ThoughtAnswer {
          kind:  "custom".into(),
          value: "   ".into(),
        }),
        "이유",
        &choice("주변 도로 혼잡")
      )
      .is_err()
    );
  }

  #[test]
  fn thought_edit_rejects_overlong_reason_and_custom_answer() {
    let long_reason = "가".repeat(501);
    assert!(
      validate_thought_edit(
        &choice("이동 편의"),
        &long_reason,
        &choice("주변 도로 혼잡")
      )
      .is_err()
    );
    let long_custom = "가".repeat(121);
    assert!(
      validate_thought_edit(
        &Some(ThoughtAnswer {
          kind:  "custom".into(),
          value: long_custom,
        }),
        "이유",
        &choice("주변 도로 혼잡")
      )
      .is_err()
    );
    let max_custom = "가".repeat(120);
    assert!(
      validate_thought_edit(
        &Some(ThoughtAnswer {
          kind:  "custom".into(),
          value: max_custom,
        }),
        "이유",
        &choice("주변 도로 혼잡")
      )
      .is_ok()
    );
  }
}
