import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from '../../Author'
import {TextChange, TextChange_JsonCodec, TextChange_UEBACodec} from '../../TextChange'

export class In implements BaboonGeneratedLatest {
    private readonly _assignment: string;
    private readonly _author: Author;
    private readonly _ifBudgetRevision: bigint | undefined;
    private readonly _ifFlowRevision: bigint | undefined;
    private readonly _ifTaskRevision: bigint | undefined;
    private readonly _key: string;
    private readonly _next: TextChange | undefined;
    private readonly _nextKey: string;
    private readonly _note: string | undefined;
    private readonly _outcome: string;
    private readonly _project: string;
    private readonly _requestKey: string | undefined;
    private readonly _task: string;

    constructor(assignment: string, author: Author, ifBudgetRevision: bigint | undefined, ifFlowRevision: bigint | undefined, ifTaskRevision: bigint | undefined, key: string, next: TextChange | undefined, nextKey: string, note: string | undefined, outcome: string, project: string, requestKey: string | undefined, task: string) {
        this._assignment = assignment
        this._author = author
        this._ifBudgetRevision = ifBudgetRevision
        this._ifFlowRevision = ifFlowRevision
        this._ifTaskRevision = ifTaskRevision
        this._key = key
        this._next = next
        this._nextKey = nextKey
        this._note = note
        this._outcome = outcome
        this._project = project
        this._requestKey = requestKey
        this._task = task
    }

    public get assignment(): string {
        return this._assignment;
    }
    public get author(): Author {
        return this._author;
    }
    public get ifBudgetRevision(): bigint | undefined {
        return this._ifBudgetRevision;
    }
    public get ifFlowRevision(): bigint | undefined {
        return this._ifFlowRevision;
    }
    public get ifTaskRevision(): bigint | undefined {
        return this._ifTaskRevision;
    }
    public get key(): string {
        return this._key;
    }
    public get next(): TextChange | undefined {
        return this._next;
    }
    public get nextKey(): string {
        return this._nextKey;
    }
    public get note(): string | undefined {
        return this._note;
    }
    public get outcome(): string {
        return this._outcome;
    }
    public get project(): string {
        return this._project;
    }
    public get requestKey(): string | undefined {
        return this._requestKey;
    }
    public get task(): string {
        return this._task;
    }

    public toJSON(): Record<string, unknown> {
        return {
            assignment: this._assignment,
            author: this._author,
            ifBudgetRevision: this._ifBudgetRevision !== undefined ? this._ifBudgetRevision : undefined,
            ifFlowRevision: this._ifFlowRevision !== undefined ? this._ifFlowRevision : undefined,
            ifTaskRevision: this._ifTaskRevision !== undefined ? this._ifTaskRevision : undefined,
            key: this._key,
            next: this._next !== undefined ? this._next : undefined,
            nextKey: this._nextKey,
            note: this._note !== undefined ? this._note : undefined,
            outcome: this._outcome,
            project: this._project,
            requestKey: this._requestKey !== undefined ? this._requestKey : undefined,
            task: this._task
        };
    }

    public with(overrides: {assignment?: string; author?: Author; ifBudgetRevision?: bigint | undefined; ifFlowRevision?: bigint | undefined; ifTaskRevision?: bigint | undefined; key?: string; next?: TextChange | undefined; nextKey?: string; note?: string | undefined; outcome?: string; project?: string; requestKey?: string | undefined; task?: string}): In {
        return new In(
            'assignment' in overrides ? overrides.assignment! : this._assignment,
            'author' in overrides ? overrides.author! : this._author,
            'ifBudgetRevision' in overrides ? overrides.ifBudgetRevision! : this._ifBudgetRevision,
            'ifFlowRevision' in overrides ? overrides.ifFlowRevision! : this._ifFlowRevision,
            'ifTaskRevision' in overrides ? overrides.ifTaskRevision! : this._ifTaskRevision,
            'key' in overrides ? overrides.key! : this._key,
            'next' in overrides ? overrides.next! : this._next,
            'nextKey' in overrides ? overrides.nextKey! : this._nextKey,
            'note' in overrides ? overrides.note! : this._note,
            'outcome' in overrides ? overrides.outcome! : this._outcome,
            'project' in overrides ? overrides.project! : this._project,
            'requestKey' in overrides ? overrides.requestKey! : this._requestKey,
            'task' in overrides ? overrides.task! : this._task
        );
    }

    public static fromPlain(obj: {assignment: string; author: Author; ifBudgetRevision: bigint | undefined; ifFlowRevision: bigint | undefined; ifTaskRevision: bigint | undefined; key: string; next: TextChange | undefined; nextKey: string; note: string | undefined; outcome: string; project: string; requestKey: string | undefined; task: string}): In {
        return new In(
            obj.assignment,
            obj.author,
            obj.ifBudgetRevision,
            obj.ifFlowRevision,
            obj.ifTaskRevision,
            obj.key,
            obj.next,
            obj.nextKey,
            obj.note,
            obj.outcome,
            obj.project,
            obj.requestKey,
            obj.task
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/FlowService/flowPassAdvance#in'
    public baboonTypeIdentifier() {
        return In.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return In.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return In.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return In.BaboonMinReaderVersions
    }
    public static jsonCodec(): In_JsonCodec {
        return In_JsonCodec.instance
    }
    public static binCodec(): In_UEBACodec {
        return In_UEBACodec.instance
    }
}

export class In_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: In): unknown {
        if (this !== In_JsonCodec.lazyInstance.value) {
          return In_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "assignment": value.assignment,
            "author": Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "ifBudgetRevision": value.ifBudgetRevision === undefined ? null : value.ifBudgetRevision.toString(),
            "ifFlowRevision": value.ifFlowRevision === undefined ? null : value.ifFlowRevision.toString(),
            "ifTaskRevision": value.ifTaskRevision === undefined ? null : value.ifTaskRevision.toString(),
            "key": value.key,
            "next": value.next === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.next),
            "nextKey": value.nextKey,
            "note": value.note === undefined ? null : value.note,
            "outcome": value.outcome,
            "project": value.project,
            "requestKey": value.requestKey === undefined ? null : value.requestKey,
            "task": value.task,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            obj["assignment"] as string,
            Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["ifBudgetRevision"] === undefined || obj["ifBudgetRevision"] === null ? undefined : obj["ifBudgetRevision"] === undefined || obj["ifBudgetRevision"] === null ? undefined : BaboonInt64.read(obj["ifBudgetRevision"], "i64/u64"),
            obj["ifFlowRevision"] === undefined || obj["ifFlowRevision"] === null ? undefined : obj["ifFlowRevision"] === undefined || obj["ifFlowRevision"] === null ? undefined : BaboonInt64.read(obj["ifFlowRevision"], "i64/u64"),
            obj["ifTaskRevision"] === undefined || obj["ifTaskRevision"] === null ? undefined : obj["ifTaskRevision"] === undefined || obj["ifTaskRevision"] === null ? undefined : BaboonInt64.read(obj["ifTaskRevision"], "i64/u64"),
            obj["key"] as string,
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["next"]),
            obj["nextKey"] as string,
            obj["note"] === undefined || obj["note"] === null ? undefined : obj["note"] === undefined || obj["note"] === null ? undefined : obj["note"] as string,
            obj["outcome"] as string,
            obj["project"] as string,
            obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] as string,
            obj["task"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/FlowService/flowPassAdvance#in'
    public baboonTypeIdentifier() {
        return In_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_JsonCodec())
    public static get instance(): In_JsonCodec {
        return In_JsonCodec.lazyInstance.value
    }
}

export class In_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void {
        if (this !== In_UEBACodec.lazyInstance.value) {
            In_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.assignment);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                Author_UEBACodec.instance.encode(ctx, value.author, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.ifBudgetRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.ifBudgetRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.ifFlowRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.ifFlowRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.ifTaskRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.ifTaskRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.key);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.next === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.next, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.nextKey);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.note === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.note);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.outcome);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.requestKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.requestKey);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.task);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.assignment);
            Author_UEBACodec.instance.encode(ctx, value.author, writer);
            if (value.ifBudgetRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ifBudgetRevision);
            }
            if (value.ifFlowRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ifFlowRevision);
            }
            if (value.ifTaskRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ifTaskRevision);
            }
            BinTools.writeString(writer, value.key);
            if (value.next === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.next, writer);
            }
            BinTools.writeString(writer, value.nextKey);
            if (value.note === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.note);
            }
            BinTools.writeString(writer, value.outcome);
            BinTools.writeString(writer, value.project);
            if (value.requestKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.requestKey);
            }
            BinTools.writeString(writer, value.task);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 13);
        if (ctx.useIndices && indexCount !== 13) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const assignment = BinTools.readString(reader);
        const author = Author_UEBACodec.instance.decode(ctx, reader);
        const ifBudgetRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const ifFlowRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const ifTaskRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const key = BinTools.readString(reader);
        const next = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const nextKey = BinTools.readString(reader);
        const note = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const outcome = BinTools.readString(reader);
        const project = BinTools.readString(reader);
        const requestKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const task = BinTools.readString(reader);
        return new In(
            assignment,
            author,
            ifBudgetRevision,
            ifFlowRevision,
            ifTaskRevision,
            key,
            next,
            nextKey,
            note,
            outcome,
            project,
            requestKey,
            task,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/FlowService/flowPassAdvance#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}