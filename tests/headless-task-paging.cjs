async page => {
 const origin=new URL(page.url()).origin,checks=[],errors=[],external=[];let stage='setup';
 try {
  page.on('pageerror',e=>errors.push(String(e)));await page.context().route('**/*',async r=>{if(new URL(r.request().url()).origin===origin)await r.continue();else{external.push(r.request().url());await r.abort();}});
  await page.addInitScript(()=>{let n=1;window.isTauri=true;window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener(){}};window.__TAURI_INTERNALS__={transformCallback(){return n++;},unregisterCallback(){},async invoke(c,a={}){if(c==='operate')return(await fetch('/__test__/operate',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(a.request)})).json();if(['pending_edits','close_confirmed','plugin:event|listen','plugin:event|unlisten'].includes(c))return n++;throw Error('Unexpected IPC '+c);}};});
  const control=async(step,input={})=>{const r=await page.request.post(origin+'/__test__/control',{data:{step,input}});if(!r.ok())throw Error(await r.text());return r.json();};const check=(v,s)=>{if(!v)throw Error(s);checks.push(s);};
  await control('configure',{theme:'light',phase:'main'});const info=await control('init');await page.setViewportSize({width:1440,height:900});await page.goto(origin);await page.getByLabel('Workspace path').fill(info.path);await page.getByRole('button',{name:'Create workspace',exact:true}).click();await page.locator('.home').waitFor();
  const today=(await control('home',{view:'tasks_calendar_week'})).date;await control('task_paging_seed',{date:today});
  const tasksRoot=()=>page.locator('.workspace-tab-panel.active .home-tasks[data-home-section="task"]').first();
  const rows=root=>root.locator('.home-item');
  const settled=async(root,count)=>{await page.waitForFunction(([el,n])=>el.querySelectorAll('.home-item').length===n,[await root.elementHandle(),count],{timeout:15000});};
  const view=async(name)=>{const root=tasksRoot();await root.getByRole('group',{name:'Tasks views'}).getByRole('button',{name,exact:true}).click();return root;};
  if(await page.locator('.desktop-sidebar').getAttribute('aria-hidden')==='true')await page.getByRole('button',{name:'Expand sidebar'}).click();
  await page.getByRole('navigation',{name:'Sections'}).getByRole('button',{name:'Tasks',exact:true}).click();

  stage='Inbox';let root=await view('Inbox');await settled(root,10);
  check(await page.getByRole('main',{name:'Tasks page',exact:true}).locator('[data-home-section="project"]').count()===0,'Tasks has no separate Projects section');
  check(await root.getByText('Pending tasks without a local Project relation. Linking one to a project removes it from this view.').count()===0,'Inbox omits the explanatory note');

  stage='Scheduled';root=await view('Scheduled');await settled(root,14);
  check(await root.getByRole('button',{name:'Load more',exact:true}).isVisible(),'Scheduled loads fourteen tasks first');
  await root.getByRole('button',{name:'Load more',exact:true}).click();await settled(root,16);
  check(await root.getByRole('button',{name:'Load more',exact:true}).count()===0,'Scheduled accumulates the remaining page');

  stage='No Due';root=await view('No Due');await settled(root,14);
  check(await root.getByRole('button',{name:'Load more',exact:true}).isVisible(),'No Due loads fourteen tasks first');
  await root.getByRole('button',{name:'Load more',exact:true}).click();await settled(root,16);
  check(await root.getByRole('button',{name:'Load more',exact:true}).count()===0,'No Due accumulates the remaining page');

  stage='All';root=await view('All');await settled(root,14);
  check(await root.getByRole('button',{name:'Load more',exact:true}).isVisible(),'All loads fourteen tasks first');
  await root.getByRole('button',{name:'Load more',exact:true}).click();await settled(root,28);
  check(await root.getByRole('button',{name:'Load more',exact:true}).isVisible(),'All keeps Load more while another page exists');

  stage='Home Scheduled';await page.getByRole('navigation',{name:'Sections'}).getByRole('button',{name:'Home',exact:true}).click();root=await view('Scheduled');await settled(root,14);
  check(await root.getByRole('button',{name:'Load more',exact:true}).isVisible(),'Home Scheduled shares the fourteen-task page');
  await root.getByRole('button',{name:'Load more',exact:true}).press('Enter');
  await page.getByRole('main',{name:'Tasks page',exact:true}).waitFor();
  check(await root.getByRole('group',{name:'Tasks views'}).getByRole('button',{name:'Scheduled',exact:true}).getAttribute('aria-pressed')==='true','Home Load more opens the Tasks page and keeps Scheduled selected');

  stage='Home Done';
  await page.getByRole('navigation',{name:'Sections'}).getByRole('button',{name:'Home',exact:true}).click();
  root=tasksRoot();
  const completed=await control('entity_create',{kind:'task',title:'Synthetic completed task',payload:{state:'done'}});
  const homeTabs=root.getByRole('group',{name:'Tasks views'});
  const labels=(await homeTabs.getByRole('button').allTextContents()).map(label=>label.trim());
  check(labels.at(-2)==='Done' && labels.at(-1)==='All','Home puts Done directly before All');
  check(!await root.getByRole('button',{name:'More views',exact:true}).count(),'Home omits the Tasks overflow menu');
  await view('Done');
  const completedRow=root.locator(`[data-entity-id="${completed.id}"]`);
  await completedRow.waitFor();
  check(await homeTabs.getByRole('button',{name:'Done',exact:true}).getAttribute('aria-pressed')==='true','Home Done selects the completed task view');
  await view('All');await settled(root,14);
  check(!await completedRow.count(),'Home All still excludes completed tasks');

  stage='Project group controls';
  const project=await control('entity_create',{kind:'project',title:'Synthetic grouped project',payload:{state:'doing'}});
  const task=await control('entity_create',{kind:'task',title:'Synthetic grouped task',payload:{state:'todo'}});
  await control('relation_add',{source_id:task.id,target_id:project.id,kind:'project',expected_revision:task.revision});
  await page.getByRole('navigation',{name:'Sections'}).getByRole('button',{name:'Tasks',exact:true}).click();
  root=await view('Today');
  const group=root.locator(`[data-group-key="project:${project.id}"]`);
  const row=group.getByRole('button',{name:'Open Synthetic grouped task',exact:true});
  await row.waitFor();
  const chevron=group.locator('.task-group-toggle');
  await chevron.press('Space');
  check(await chevron.getAttribute('aria-expanded')==='false' && !await row.isVisible(),'Group chevron hides tasks by keyboard');
  await group.getByRole('button',{name:'Open Synthetic grouped project',exact:true}).click();
  const peek=page.locator('.workspace-tab-panel.peek:not(.peek-hidden):visible').last();
  await peek.getByLabel('Entity title').waitFor();
  check(await peek.getByLabel('Entity title').inputValue()===project.title,'Project name opens the original');
  await peek.getByRole('button',{name:'Close peek',exact:true}).click();await peek.waitFor({state:'hidden'});
  check(await chevron.getAttribute('aria-expanded')==='false','Opening the project keeps its group collapsed');

  stage='Today after a priority edit';
  await chevron.press('Space');
  await row.click();
  await peek.getByRole('button',{name:'Task priority: Normal',exact:true}).click();
  const high = peek.getByRole('menuitemradio',{name:'High',exact:true});
  check(await high.locator('.task-high-priority').isVisible(),'Priority menu shows the High flame');
  await high.click();
  await peek.getByRole('button',{name:/^Save/}).first().click();
  await peek.locator('.save-status').filter({hasText:/^Saved$/}).waitFor();
  await peek.getByRole('button',{name:'Close peek',exact:true}).click();
  await peek.waitFor({state:'hidden'});
  const flame = row.locator('.task-high-priority');
  await flame.waitFor();
  check(await flame.isVisible(),'Saving High refreshes the open Today list');
  check(await flame.evaluate(icon => icon.previousElementSibling?.getBoundingClientRect().right < icon.getBoundingClientRect().left),'The High flame follows the task title');

  check(!errors.length&&!external.length,'No page errors or external requests');await control('finish',{ok:true,checks});return{ok:true,count:checks.length};
 }catch(e){throw Error(`${stage}: ${e.stack||e}`);}
}
