import {type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService} from '../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonWiringException} from '../../../BaboonSharedRuntime'
import {type TaskService} from './service'
import {In_JsonCodec as taskadd_In_JsonCodec, In_UEBACodec as taskadd_In_UEBACodec} from './taskadd/in'
import {Out_JsonCodec as taskadd_Out_JsonCodec, Out_UEBACodec as taskadd_Out_UEBACodec} from './taskadd/out'
import {In_JsonCodec as taskarchive_In_JsonCodec, In_UEBACodec as taskarchive_In_UEBACodec} from './taskarchive/in'
import {Out_JsonCodec as taskarchive_Out_JsonCodec, Out_UEBACodec as taskarchive_Out_UEBACodec} from './taskarchive/out'
import {In_JsonCodec as taskcontext_In_JsonCodec, In_UEBACodec as taskcontext_In_UEBACodec} from './taskcontext/in'
import {Out_JsonCodec as taskcontext_Out_JsonCodec, Out_UEBACodec as taskcontext_Out_UEBACodec} from './taskcontext/out'
import {In_JsonCodec as taskdelete_In_JsonCodec, In_UEBACodec as taskdelete_In_UEBACodec} from './taskdelete/in'
import {Out_JsonCodec as taskdelete_Out_JsonCodec, Out_UEBACodec as taskdelete_Out_UEBACodec} from './taskdelete/out'
import {In_JsonCodec as taskhistory_In_JsonCodec, In_UEBACodec as taskhistory_In_UEBACodec} from './taskhistory/in'
import {Out_JsonCodec as taskhistory_Out_JsonCodec, Out_UEBACodec as taskhistory_Out_UEBACodec} from './taskhistory/out'
import {In_JsonCodec as tasklink_In_JsonCodec, In_UEBACodec as tasklink_In_UEBACodec} from './tasklink/in'
import {Out_JsonCodec as tasklink_Out_JsonCodec, Out_UEBACodec as tasklink_Out_UEBACodec} from './tasklink/out'
import {In_JsonCodec as tasklinks_In_JsonCodec, In_UEBACodec as tasklinks_In_UEBACodec} from './tasklinks/in'
import {Out_JsonCodec as tasklinks_Out_JsonCodec, Out_UEBACodec as tasklinks_Out_UEBACodec} from './tasklinks/out'
import {In_JsonCodec as tasklist_In_JsonCodec, In_UEBACodec as tasklist_In_UEBACodec} from './tasklist/in'
import {Out_JsonCodec as tasklist_Out_JsonCodec, Out_UEBACodec as tasklist_Out_UEBACodec} from './tasklist/out'
import {In_JsonCodec as tasklog_In_JsonCodec, In_UEBACodec as tasklog_In_UEBACodec} from './tasklog/in'
import {Out_JsonCodec as tasklog_Out_JsonCodec, Out_UEBACodec as tasklog_Out_UEBACodec} from './tasklog/out'
import {In_JsonCodec as taskmove_In_JsonCodec, In_UEBACodec as taskmove_In_UEBACodec} from './taskmove/in'
import {Out_JsonCodec as taskmove_Out_JsonCodec, Out_UEBACodec as taskmove_Out_UEBACodec} from './taskmove/out'
import {In_JsonCodec as tasknote_In_JsonCodec, In_UEBACodec as tasknote_In_UEBACodec} from './tasknote/in'
import {Out_JsonCodec as tasknote_Out_JsonCodec, Out_UEBACodec as tasknote_Out_UEBACodec} from './tasknote/out'
import {In_JsonCodec as taskprojects_In_JsonCodec, In_UEBACodec as taskprojects_In_UEBACodec} from './taskprojects/in'
import {Out_JsonCodec as taskprojects_Out_JsonCodec, Out_UEBACodec as taskprojects_Out_UEBACodec} from './taskprojects/out'
import {In_JsonCodec as taskread_In_JsonCodec, In_UEBACodec as taskread_In_UEBACodec} from './taskread/in'
import {Out_JsonCodec as taskread_Out_JsonCodec, Out_UEBACodec as taskread_Out_UEBACodec} from './taskread/out'
import {In_JsonCodec as taskreopen_In_JsonCodec, In_UEBACodec as taskreopen_In_UEBACodec} from './taskreopen/in'
import {Out_JsonCodec as taskreopen_Out_JsonCodec, Out_UEBACodec as taskreopen_Out_UEBACodec} from './taskreopen/out'
import {In_JsonCodec as taskshow_In_JsonCodec, In_UEBACodec as taskshow_In_UEBACodec} from './taskshow/in'
import {Out_JsonCodec as taskshow_Out_JsonCodec, Out_UEBACodec as taskshow_Out_UEBACodec} from './taskshow/out'
import {In_JsonCodec as tasktags_In_JsonCodec, In_UEBACodec as tasktags_In_UEBACodec} from './tasktags/in'
import {Out_JsonCodec as tasktags_Out_JsonCodec, Out_UEBACodec as tasktags_Out_UEBACodec} from './tasktags/out'
import {In_JsonCodec as taskunlink_In_JsonCodec, In_UEBACodec as taskunlink_In_UEBACodec} from './taskunlink/in'
import {Out_JsonCodec as taskunlink_Out_JsonCodec, Out_UEBACodec as taskunlink_Out_UEBACodec} from './taskunlink/out'
import {In_JsonCodec as taskupdate_In_JsonCodec, In_UEBACodec as taskupdate_In_UEBACodec} from './taskupdate/in'
import {Out_JsonCodec as taskupdate_Out_JsonCodec, Out_UEBACodec as taskupdate_Out_UEBACodec} from './taskupdate/out'
import {In_JsonCodec as taskupdatebulk_In_JsonCodec, In_UEBACodec as taskupdatebulk_In_UEBACodec} from './taskupdatebulk/in'
import {Out_JsonCodec as taskupdatebulk_Out_JsonCodec, Out_UEBACodec as taskupdatebulk_Out_UEBACodec} from './taskupdatebulk/out'

export async function invokeJson_TaskService(
    method: BaboonMethodId,
    data: string,
    impl: TaskService,
    ctx: BaboonCodecContext
): Promise<string> {
    switch (method.methodName) {
        case "taskAdd": {
            const decoded = taskadd_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskAdd(decoded);
            return JSON.stringify(taskadd_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskShow": {
            const decoded = taskshow_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskShow(decoded);
            return JSON.stringify(taskshow_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskContext": {
            const decoded = taskcontext_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskContext(decoded);
            return JSON.stringify(taskcontext_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskList": {
            const decoded = tasklist_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskList(decoded);
            return JSON.stringify(tasklist_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskProjects": {
            const decoded = taskprojects_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskProjects(decoded);
            return JSON.stringify(taskprojects_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskTags": {
            const decoded = tasktags_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskTags(decoded);
            return JSON.stringify(tasktags_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskUpdate": {
            const decoded = taskupdate_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskUpdate(decoded);
            return JSON.stringify(taskupdate_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskUpdateBulk": {
            const decoded = taskupdatebulk_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskUpdateBulk(decoded);
            return JSON.stringify(taskupdatebulk_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskDelete": {
            const decoded = taskdelete_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskDelete(decoded);
            return JSON.stringify(taskdelete_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskNote": {
            const decoded = tasknote_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskNote(decoded);
            return JSON.stringify(tasknote_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskLog": {
            const decoded = tasklog_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskLog(decoded);
            return JSON.stringify(tasklog_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskHistory": {
            const decoded = taskhistory_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskHistory(decoded);
            return JSON.stringify(taskhistory_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskMove": {
            const decoded = taskmove_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskMove(decoded);
            return JSON.stringify(taskmove_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskArchive": {
            const decoded = taskarchive_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskArchive(decoded);
            return JSON.stringify(taskarchive_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskReopen": {
            const decoded = taskreopen_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskReopen(decoded);
            return JSON.stringify(taskreopen_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskLink": {
            const decoded = tasklink_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskLink(decoded);
            return JSON.stringify(tasklink_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskUnlink": {
            const decoded = taskunlink_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskUnlink(decoded);
            return JSON.stringify(taskunlink_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskLinks": {
            const decoded = tasklinks_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskLinks(decoded);
            return JSON.stringify(tasklinks_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskRead": {
            const decoded = taskread_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskRead(decoded);
            return JSON.stringify(taskread_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export async function invokeUeba_TaskService(
    method: BaboonMethodId,
    data: Uint8Array,
    impl: TaskService,
    ctx: BaboonCodecContext
): Promise<Uint8Array> {
    switch (method.methodName) {
        case "taskAdd": {
            const reader = new BaboonBinReader(data);
            const decoded = taskadd_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskAdd(decoded);
            const writer = new BaboonBinWriter();
            taskadd_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskShow": {
            const reader = new BaboonBinReader(data);
            const decoded = taskshow_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskShow(decoded);
            const writer = new BaboonBinWriter();
            taskshow_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskContext": {
            const reader = new BaboonBinReader(data);
            const decoded = taskcontext_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskContext(decoded);
            const writer = new BaboonBinWriter();
            taskcontext_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskList": {
            const reader = new BaboonBinReader(data);
            const decoded = tasklist_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskList(decoded);
            const writer = new BaboonBinWriter();
            tasklist_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskProjects": {
            const reader = new BaboonBinReader(data);
            const decoded = taskprojects_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskProjects(decoded);
            const writer = new BaboonBinWriter();
            taskprojects_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskTags": {
            const reader = new BaboonBinReader(data);
            const decoded = tasktags_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskTags(decoded);
            const writer = new BaboonBinWriter();
            tasktags_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskUpdate": {
            const reader = new BaboonBinReader(data);
            const decoded = taskupdate_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskUpdate(decoded);
            const writer = new BaboonBinWriter();
            taskupdate_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskUpdateBulk": {
            const reader = new BaboonBinReader(data);
            const decoded = taskupdatebulk_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskUpdateBulk(decoded);
            const writer = new BaboonBinWriter();
            taskupdatebulk_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskDelete": {
            const reader = new BaboonBinReader(data);
            const decoded = taskdelete_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskDelete(decoded);
            const writer = new BaboonBinWriter();
            taskdelete_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskNote": {
            const reader = new BaboonBinReader(data);
            const decoded = tasknote_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskNote(decoded);
            const writer = new BaboonBinWriter();
            tasknote_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskLog": {
            const reader = new BaboonBinReader(data);
            const decoded = tasklog_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskLog(decoded);
            const writer = new BaboonBinWriter();
            tasklog_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskHistory": {
            const reader = new BaboonBinReader(data);
            const decoded = taskhistory_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskHistory(decoded);
            const writer = new BaboonBinWriter();
            taskhistory_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskMove": {
            const reader = new BaboonBinReader(data);
            const decoded = taskmove_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskMove(decoded);
            const writer = new BaboonBinWriter();
            taskmove_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskArchive": {
            const reader = new BaboonBinReader(data);
            const decoded = taskarchive_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskArchive(decoded);
            const writer = new BaboonBinWriter();
            taskarchive_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskReopen": {
            const reader = new BaboonBinReader(data);
            const decoded = taskreopen_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskReopen(decoded);
            const writer = new BaboonBinWriter();
            taskreopen_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskLink": {
            const reader = new BaboonBinReader(data);
            const decoded = tasklink_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskLink(decoded);
            const writer = new BaboonBinWriter();
            tasklink_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskUnlink": {
            const reader = new BaboonBinReader(data);
            const decoded = taskunlink_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskUnlink(decoded);
            const writer = new BaboonBinWriter();
            taskunlink_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskLinks": {
            const reader = new BaboonBinReader(data);
            const decoded = tasklinks_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskLinks(decoded);
            const writer = new BaboonBinWriter();
            tasklinks_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskRead": {
            const reader = new BaboonBinReader(data);
            const decoded = taskread_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskRead(decoded);
            const writer = new BaboonBinWriter();
            taskread_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export class TaskServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "TaskService";
    private readonly impl: TaskService;
    

    constructor(impl: TaskService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string> {
        return invokeJson_TaskService(method, data, this.impl, ctx);
    }
}

export class TaskServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "TaskService";
    private readonly impl: TaskService;
    

    constructor(impl: TaskService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array> {
        return invokeUeba_TaskService(method, data, this.impl, ctx);
    }
}